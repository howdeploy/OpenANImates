//! Measured correction for a separable high-heel pair. Never fabricate a foot or infer a heel from a name.
use super::{hands, Mat4, Quat, Rig, Role, Trs, Vec3};
use super::super::wardrobe_interaction::Kind;
use crate::Companion;

#[derive(Clone, Copy)]
struct Sample { p:Vec3, ankle:f32, toe:f32 }

#[derive(Clone)]
struct Side {
    #[cfg(test)] backing:Vec<usize>,
    bend:Option<Bend>, foot:usize, toe:usize, axis_local:Vec3, angle:f32, toe_pitch:f32, toe_y:f32, sole_shift:f32, clearance:f32,
}
pub(super) struct Pair { sides:[Side;2], parts:Vec<usize>, shift:f32, shapes:Vec<(usize,usize)> }


// A sparse last ring can remain suspended even when the centre of each
// pad touches the floor. Compress only the low surface of the loaded pads.
// The mapping of height is strictly increasing, including below the skin
// (stocking thickness). Its derivative returns to one at the boundary.
fn pad_delta(height:f32,range:f32)->f32 {
    let u=((height.abs()/range-0.35)/0.65).clamp(0.,1.);
    -0.64*height*(1.-u*u*(3.-2.*u))
}

// A pressure band deeper than the toe box also pulls down its upper
// surface. Fade out compression and downward flexion together as the
// authored distal thickness falls below the pad's working depth.
fn toe_load(back: &[Sample], forward: Vec3) -> f32 {
    let (mut rear, mut tip) = (f32::INFINITY, f32::NEG_INFINITY);
    for s in back {
        let x = s.p.dot(forward);
        rear = rear.min(x);
        tip = tip.max(x);
    }
    let length = tip - rear;
    let (mut floor, mut top) = (f32::INFINITY, f32::NEG_INFINITY);
    for s in back {
        if tip - s.p.dot(forward) <= length * 0.11 {
            floor = floor.min(s.p.y);
            top = top.max(s.p.y);
        }
    }
    let ratio = (top - floor) / pad_range(length);
    let u = ((ratio - 0.75) / 0.20).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

fn pad_range(length: f32) -> f32 {
    (length * 0.14).clamp(0.020, 0.030)
}

// A stocking may have received a provisional duplicate before the posed
// skeleton was available. Only discard it when one opaque authored skin
// covers the entire duplicate, including both ankles and the toe tips.
fn covered(shell:&[Vec3],skin:&[Vec3],tolerance:f32,ankle:f32)->bool{
    use std::collections::HashMap;
    if shell.is_empty() || skin.is_empty() || !tolerance.is_finite() || tolerance<=0. {return false;}
    let cell=|v:Vec3|(v/tolerance).floor().as_ivec3();
    let mut grid=HashMap::<_,Vec<Vec3>>::new();
    for &p in skin {
        if !p.is_finite(){return false;}
        grid.entry(cell(p)).or_default().push(p);
    }
    shell.iter().all(|&p|{
        if !p.is_finite(){return false;}
        let key=cell(p);
        // Keep a tight match at the sole. Allow for coarser rings and
        // clothing thickness further up the leg.
        let radius=if p.y<ankle+tolerance {tolerance*0.55} else {tolerance};
        for x in -1..=1 {for y in -1..=1 {for z in -1..=1 {
            let neighbor=key.wrapping_add(glam::IVec3::new(x,y,z));
            if grid.get(&neighbor).is_some_and(|v|v.iter().any(|q|q.distance_squared(p)<=radius*radius)){
                return true;
            }
        }}}
        false
    })
}

// Very high arches may have the toe pivot well above the sole. Rotating
// there can fold the tip back under the midfoot. Bake a common spatial
// deformation into a runtime-only blend shape, independent of layer weights.
#[derive(Clone,Copy)]
struct Bend { floor:Option<f32>, shorten:f32, ankle:Vec3, toe:Vec3, fwd:Vec3, depth:f32, span:f32, angle:f32, pitch:f32, drop:f32 }
impl Bend {
    fn offset(self,p:Vec3)->Vec3 {
        let smooth=|x:f32|{let x=x.clamp(0.,1.);x*x*(3.-2.*x)};
        let axis=self.fwd.cross(Vec3::Y);
        let q=Quat::from_axis_angle(axis,self.angle);
        let qt=Quat::from_axis_angle(axis,self.pitch);
        // Roll around a point inside the heel pad. Blending angles instead
        // of positions preserves radial thickness throughout the ankle.
        let pivot=self.ankle-Vec3::Y*(0.52*self.depth);
        let cuff=smooth(0.52+(pivot.y-p.y)/(1.65*self.span));
        if cuff<=0. {return Vec3::ZERO;}
        let roll=Quat::from_axis_angle(axis,self.angle*cuff);
        let prox=pivot+roll*(p-pivot);
        // Keep enough room for the toe pad during articulation. Limit the
        // resulting reach over the entire forefoot below, not at the toe joint.
        let dist=pivot+q*(self.toe-pivot)+qt*(p-self.toe)
            +self.fwd*(self.depth*self.angle.sin()*1.25)+Vec3::Y*self.drop;
        let v=p-self.toe;
        let u=smooth((v.dot(self.fwd)-v.y*0.6)/self.span+0.24);
        let mut delta=prox.lerp(dist,u*cuff)-p;
        let reach=(p+delta-pivot).dot(self.fwd).max(0.);
        delta-=self.fwd*(self.shorten*reach*smooth(reach/self.span));
        // Spread load across the soft underside, preserving the dorsal outline.
        if let Some(floor)=self.floor {
            let h=(p.y+delta.y-floor).max(0.);
            let pad=1.-smooth(h/(self.span*0.25));
            delta.y-=h*pad*0.76*cuff;
        }
        delta
    }
    fn calibrate(ankle:Vec3,toe:Vec3,back:&[Sample],shoe:&[Vec3],rise:f32)->Option<(Self,f32)>{
        let fwd=((toe-ankle)*Vec3::new(1.,0.,1.)).try_normalize()?;
        let depth=toe.y-back.iter().map(|s|s.p.y).reduce(f32::min)?;
        let span=ankle.distance(toe)*0.66;
        if depth<span*0.35 || depth>span*1.25 || rise<span*0.85 {return None;}
        let mut b=Self{floor:None,shorten:0.,ankle,toe,fwd,depth,span,angle:0.,pitch:0.,drop:-0.15*depth};
        let mut best=f32::INFINITY;
        
        let floor=shoe.iter().map(|p|p.y).reduce(f32::min)?;
        let mut bands=[Vec::new(),Vec::new(),Vec::new()];
        for s in back {
            let z=(s.p-toe).dot(fwd)/span;
            bands[if z< -0.75{0}else if z<0.15{1}else{2}].push(s.p);
        }
        for g in &mut bands {if g.is_empty(){return None;}let mut low=std::collections::BTreeMap::<i32,Vec3>::new();
            for &p in g.iter(){
                let k=((p-toe).dot(fwd)*1000.).round() as i32;
                let entry=low.entry(k).or_insert(p);if entry.y>p.y{*entry=p;}
            }
            *g=low.into_values().collect();}
        for i in 28..=49 {for j in -5..=4 {for k in 0..=8 {
            let next=Self{angle:(i as f32).to_radians(),pitch:(j as f32).to_radians(),drop:-(k as f32)*depth*0.03,..b};
            let h=bands.each_ref().map(|g|g.iter().map(|&p|p.y+next.offset(p).y).fold(f32::INFINITY,f32::min));
            let cost=(h[0]-h[1]).powi(2)+(h[1]-h[2]).powi(2)+0.01*next.drop.powi(2)+0.0001*next.pitch.powi(2);
            if cost<best{best=cost;b=next;}
        }}}
        let shift=floor-back.iter().map(|s|s.p.y+b.offset(s.p).y).reduce(f32::min)?;
        b.floor=Some(floor-shift);
        // Use the physical heel-to-tip chord, including the vertical
        // component in the lifted pose. Distribute excess reach from the
        // ankle to the toes so the tip cannot fold into the ball of the foot.
        let z=|p:Vec3|(p-ankle).dot(fwd);
        let heel=back.iter().min_by(|a,b|z(a.p).total_cmp(&z(b.p)))?.p;
        let tip=back.iter().max_by(|a,b|z(a.p).total_cmp(&z(b.p)))?.p;
        let chord=(z(tip)-z(heel)).hypot(heel.y-tip.y);
        let mut rear=f32::INFINITY;
        let mut front=f32::NEG_INFINITY;
        for s in back{
            let reach=z(s.p+b.offset(s.p));
            rear=rear.min(reach);
            front=front.max(reach);
        }
        if front>span {b.shorten=((front-rear-chord)/front).clamp(0.,0.35);}
        (-0.20..=0.009).contains(&shift).then_some((b,shift))
    }
}

fn desc(mut n:usize,j:usize,parents:&[Option<usize>])->bool{
    for _ in 0..parents.len(){ if n==j{return true;} if let Some(p)=parents[n]{n=p}else{break;} }
    false
}

fn band_low(s:&[Vec3],lo:f32,hi:f32,origin:Vec3,fwd:Vec3)->Option<f32>{
    let mut v=s.iter().filter(|p|{let x=(**p-origin).dot(fwd); x>=lo && x<=hi}).map(|p|p.y).collect::<Vec<_>>();
    if v.len()<3{return None;}
    v.sort_by(f32::total_cmp);Some(v[(v.len()-1)/16])
}
/// Measurements are in authored physical metres. Compare the *backing* slope against both
/// actual shoe contact patches; simply having a thick sole or pitched ankle proves nothing.
fn fit(ankle:Vec3,toe:Vec3,back:&[Sample],shoe:&[Vec3])->Option<(Vec3,f32,f32,f32,f32,f32)>{
    if back.len()<18||shoe.len()<12{return None;}
    let fwd=((toe-ankle)*Vec3::new(1.,0.,1.)).try_normalize()?;
    let axis=fwd.cross(Vec3::Y);
    let points=back.iter().map(|p|p.p).collect::<Vec<_>>();
    let mut along=points.iter().map(|p|(*p-ankle).dot(fwd)).collect::<Vec<_>>();
    if along.iter().any(|a|!a.is_finite()){return None;}
    along.sort_by(f32::total_cmp);
    // Do not remove a single isolated heel ring on a sparse mesh.
    // The usual trimmed range needs multiple samples at each end.
    let trim=if along.len()/60>=2 {along.len()/60} else {0};
    let lo=along[trim];let hi=along[along.len()-1-trim];let len=hi-lo;
    if !(0.07..=0.46).contains(&len){return None;}
    let cuts=|a:f32,b:f32|(lo+a*len,lo+b*len);
    let rear=cuts(0.01,0.28);let fore=cuts(0.58,0.85);
    let low=|p:&[Vec3],(a,b)|band_low(p,a,b,ankle,fwd);
    let rear_y=low(&points,rear)?;let fore_y=low(&points,fore)?;
    // Sparse soles can share a material with densely tessellated straps.
    // Use the third lowest distinct sample over a wide contact region.
    let contact=|(a,b)| {
        let mut ys=shoe.iter().filter_map(|p| {
            let z=(*p-ankle).dot(fwd);
            (z>=a && z<=b).then_some(p.y)
        }).collect::<Vec<_>>();
        if ys.len()<3 {return None;}
        Some(*ys.select_nth_unstable_by(2,f32::total_cmp).1)
    };
    let rear_shoe=contact(cuts(-0.15,0.32))?;
    let fore_shoe=contact(cuts(0.55,1.15))?;
    let rise=rear_y-fore_y;let rear_stack=rear_y-rear_shoe;let fore_stack=fore_y-fore_shoe;
    if rise<len*0.075 || rear_stack-fore_stack<len*0.067 || rear_stack<len*0.08 ||
        fore_stack < -len*0.035 || (rear_shoe-fore_shoe).abs()>len*0.15 {return None;}
    let shape=|angle:f32|{
        let q=Quat::from_axis_angle(axis,angle);
        // Keep the toes' authored contact pitch, rather than pointing toes into the air.
        let moved_toe=ankle+q*(toe-ankle);let shift=moved_toe-toe;
        back.iter().map(|s|s.p+(ankle+q*(s.p-ankle)-s.p)*s.ankle+shift*s.toe).collect::<Vec<_>>()
    };
    // Track the original materials' support vertices, not a moving window in screen space.
    let gap=|posed:&[Vec3]|{
        let min=|(a,b)|{
            let mut y=posed.iter().zip(&points).filter(|(_,r)|{let x=(**r-ankle).dot(fwd);x>=a&&x<=b}).map(|(p,_)|p.y).collect::<Vec<_>>();
            y.sort_by(f32::total_cmp); y[(y.len()-1)/16]
        };
        min(rear)-min(fore)
    };
    let(mut a,mut b)=(0f32,52.0f32.to_radians());
    if gap(&shape(b))>0.{return None;}
    for _ in 0..14{let t=(a+b)*0.5; if gap(&shape(t))>0.{a=t}else{b=t}}
    let seed=(a+b)*0.5;
    if seed<4f32.to_radians(){return None;}
    // A flat pair of bins is not a planted foot. In particular a baked heeled
    // mesh can then balance on its midsole with both the actual heel AND toe
    // above the floor. Use a second articulation only on an authored toe joint
    // whose vertices actually move. The rear rim should roll, not be ironed flat.
    let min_pitch = -24. * toe_load(back, fwd);
    let mut angle=seed;let mut toe_pitch=0f32;
    let u=|p:Vec3|((p-ankle).dot(fwd)-lo)/len;
    // Keep an evenly distributed lower envelope, not thousands of duplicate
    // vertices from a dense toe tip or skin above the instep. Once at load.
    let mut bins:[Vec<Sample>;20]=std::array::from_fn(|_|Vec::new());
    for &s in back{let bin=(u(s.p)*20.).floor().clamp(0.,19.) as usize;bins[bin].push(s);}
    for bin in &mut bins{bin.sort_by(|a,b|a.p.y.total_cmp(&b.p.y));bin.truncate(20);}
    let envelope=bins.into_iter().flatten().collect::<Vec<_>>();
    let groups=[(-0.02,0.11),(0.10,0.24),(0.48,0.68),(0.80,0.99)].map(|(l,h)|
        envelope.iter().enumerate().filter(|(_,s)|{let x=u(s.p);x>=l&&x<=h}).map(|(i,_)|i).collect::<Vec<_>>());
    let ordinate=|s:&Sample,qa:Quat,qt:Quat|{
        let hind=ankle+qa*(s.p-ankle);
        let toe_delta=ankle+qa*(toe-ankle)+qt*(s.p-toe)-s.p;
        s.p.y+(hind.y-s.p.y)*s.ankle+toe_delta.y*s.toe
    };
    if groups.iter().all(|g|g.len()>=3) && groups[3].iter().filter(|&&i|envelope[i].toe>0.5).count()>=3{
        let mut ys=Vec::with_capacity(envelope.len());let mut scratch=Vec::with_capacity(envelope.len());
        let mut score=|a:f32,t:f32|{
            let (qa,qt)=(Quat::from_axis_angle(axis,a),Quat::from_axis_angle(axis,t));
            ys.clear();ys.extend(envelope.iter().map(|s|ordinate(s,qa,qt)));
            let floor=ys.iter().copied().fold(f32::INFINITY,f32::min);
            let mut height=groups.each_ref().map(|g|{
                scratch.clear();scratch.extend(g.iter().map(|&i|ys[i]));let nth=(scratch.len()-1)/12;
                (*scratch.select_nth_unstable_by(nth,f32::total_cmp).1-floor)/len
            });
            // Back of heel and toe tips normally curve up by a few mm. Preserve
            // that shape; prioritise the padded heel and distal sole contacting.
            height[0]=(height[0]-0.008).max(0.);
            0.55*height[0].powi(2)+2.*height[1].powi(2)+0.8*height[2].powi(2)+1.4*height[3].powi(2)
                + 0.00006*((a-seed).powi(2)+t.powi(2))
        };
        let mut best=score(seed,0.);
        for step in [2.0_f32,0.5]{
            let (origin,baseline)=(angle.to_degrees(),toe_pitch.to_degrees());
            let (na,nt)=if step>1.{(5,12)}else{(4,4)};
            for ia in -na..=na {for it in -nt..=nt{
                let a=(origin+ia as f32*step).clamp(4.,42.).to_radians();
                let t=(baseline+it as f32*step).clamp(min_pitch,6.).to_radians();
                let cost=score(a,t);if cost<best{best=cost;angle=a;toe_pitch=t;}
            }}
        }
    }
    // Resolve residual midsole-only contact on strongly plantar-flexed rigs.
    // An ankle and toe rotation alone cannot always undo a baked-in arch.
    // Bound a vertical toe-joint correction to 8% of foot length. No mesh edits.
    let mut toe_y=0.;
    let score=|a:f32,t:f32,d:f32,samples:&[Sample]| {
        let qa=Quat::from_axis_angle(axis,a);
        let qt=Quat::from_axis_angle(axis,t);
        let mut ground=f32::INFINITY;
        let mut h=[f32::INFINITY;3];
        for s in samples {
            let y=ordinate(s,qa,qt)+d*s.toe;
            ground=ground.min(y);
            let x=u(s.p);
            let k=if x<0.28{0}else if (0.38..0.74).contains(&x){1}else if x>=0.78{2}else{continue};
            h[k]=h[k].min(y);
        }
        let gaps=h.map(|y|(y-ground)/len);
        gaps[0].powi(2)*2.+gaps[1].powi(2)+gaps[2].powi(2)*1.5
            + 0.00005*(a-seed).powi(2)+0.00002*t.powi(2)+0.002*(d/len).powi(2)
    };
    let mut best=score(angle,toe_pitch,0.,back);
    if best.is_finite() && best>0.00004 && envelope.iter().any(|s|s.toe>0.5) {
        // The lowest vertex can change when a heavily weighted toe rotates.
        // Include sparse tips when refining the sampled envelope.
        for step in [2.0_f32,0.5,0.125] {
            let samples=if step<=0.5 && back.len()<=8192 {back} else {&envelope};
            best=score(angle,toe_pitch,toe_y,samples);
            let (a0,t0,y0)=(angle.to_degrees(),toe_pitch.to_degrees(),toe_y);
            let span=if step>1. {6} else {4};
            for i in -span..=span {
                let a=(a0+i as f32*step).clamp(4.,52.).to_radians();
                for j in -span..=span {
                    let t=(t0+j as f32*step).clamp(min_pitch,6.).to_radians();
                    for k in -span..=span {
                        let d=(y0+k as f32*step*0.007*len).clamp(-0.08*len,0.08*len);
                        let cost=score(a,t,d,samples);
                        if cost<best {best=cost;angle=a;toe_pitch=t;toe_y=d;}
                    }
                }
            }
        }
    }
    let (qa,qt)=(Quat::from_axis_angle(axis,angle),Quat::from_axis_angle(axis,toe_pitch));
    // Grounding must use ALL authored support points, not the sampled envelope.
    let support=back.iter().map(|s|ordinate(s,qa,qt)+toe_y*s.toe).reduce(f32::min)?;
    let ground=shoe.iter().map(|v|v.y).reduce(f32::min)?;
    let shift=ground-support;
    if !(-0.18..=0.009).contains(&shift)||shift.abs()>len*0.70{return None}
    Some((axis,angle,toe_pitch,shift,rise,toe_y))
}

/// Small one-foot anticipatory reaction. Use the actual posed thigh/shin lengths and anatomical
/// forward pole; maintain the world orientation of the ankle (including the current heel pose).
/// Independent of calibrated heel shape: flat shoes can trigger a leg lift without a stance change.
pub(super) fn lift(r:&Rig,local:&mut [Trs],world:&mut Vec<Mat4>,side:usize,weight:f32){
    let w=weight.clamp(0.,1.);
    if w<0.0001{return;}
    let Some((chain,_))=r.foot_chain(side) else{return};
    let [hip,knee,ankle]=chain.map(|j|world[j].w_axis.truncate());
    let length=hip.distance(knee)+knee.distance(ankle);
    let Some(body)=r.body(world) else{return};
    if !length.is_finite() || length<=0.0001{return;}
    let orientation=hands::rotation(world[chain[2]]);
    let goal=ankle+(body.up*0.058+body.front*0.016)*(length*w);
    let base=[local[chain[0]].r,local[chain[1]].r];
    r.solve_leg_end(local,world,chain,goal,body.front);
    // A perfectly straight / unusual authored knee must not pop into the
    // solver's minimum bend at the first tiny residual from the spring.
    if w<0.08{
        let t=w/0.08;let t=t*t*(3.-2.*t);
        for (i,q) in base.into_iter().enumerate(){
            let j=chain[i];local[j].r=q.slerp(local[j].r,t).normalize();
        }
        r.world_into(local,world);
    }
    let restore=orientation*hands::rotation(world[chain[2]]).inverse();
    hands::world_delta(r,local,world,chain[2],restore);
    r.world_into(local,world);
}

pub(super) fn inferred_toe(r:&Rig,world:&[Mat4],foot:usize,backing:&[usize])->Option<usize>{
                let mut weights=vec![0f32;r.parents.len()];
                for &i in backing {
                    let p=&r.parts[i];let Some(sk)=p.skin else{continue};
                    let mut seen=std::collections::HashSet::new();
                    for &v in &p.indices {
                        if !seen.insert(v) {continue;}
                        for (j,w) in p.joint_weights(v as usize).filter(|(_,w)|*w>0.) {
                            let mut node=r.skins[sk].joints[j as usize];
                            while let Some(parent)=r.parents[node] {
                                if parent==foot {weights[node]+=w;break;}
                                node=parent;
                            }
                        }
                    }
                }
                let mut candidates=weights.into_iter().enumerate().filter(|&(j,w)|{
                    let delta=world[j].w_axis.truncate()-world[foot].w_axis.truncate();
                    w>=3. && delta.y<=0.015 && (0.035..=0.32).contains(&(delta*Vec3::new(1.,0.,1.)).length())
                }).collect::<Vec<_>>();
                candidates.sort_by(|a,b|b.1.total_cmp(&a.1));
                let &(j,w)=candidates.first()?;
                if candidates.get(1).is_some_and(|x|x.1>0.5*w){return None;}
                Some(j)
}

impl Pair{
    pub(super) fn bind(r:&mut Rig,world:&[Mat4],hints:&[bool],verified:&std::collections::BTreeSet<(usize,usize)>)->Option<Self>{
        let parts=r.parts.iter().enumerate().filter(|(_,p)|p.tags.role==Role::Footwear).map(|(i,_)|i).collect::<Vec<_>>();
        let first=*parts.first()?;
        // Overlapping wardrobe variants require separate calibrations. Reject instead of measuring a mix.
        if parts.iter().any(|&i|r.wear.kind(i)!=Some(Kind::Footwear) ||
            r.parts[i].tags.outfits!=r.parts[first].tags.outfits || r.parts[i].tags.hairstyles!=r.parts[first].tags.hairstyles){return None;}
        let palettes=r.skins.iter().map(|s|s.joints.iter().zip(&s.inverse).map(|(&j,&m)|world[j]*m).collect::<Vec<_>>()).collect::<Vec<_>>();
        let mut sides=Vec::new();
        let mut pads=Vec::new();
        for (f,t) in [("leftFoot","leftToes"),("rightFoot","rightToes")]{
            let foot=*r.bones.get(f)?;
            let side=sides.len();
            let backing=r.parts.iter().enumerate().filter_map(|(i,p)| {
                let allowed=!p.synthetic_inner && !parts.contains(&i) &&
                    (verified.contains(&(i,side)) || p.tags.role==Role::Skin || p.skin_material_rank>0 ||
                     p.tags.role==Role::Plain&&hints.get(i).copied().unwrap_or(false) ||
                     p.tags.role==Role::Stockings&&p.opaque_backing&&r.wear.kind(i).is_none());
                (allowed && (p.tags.outfits.is_none() || p.tags.outfits==r.parts[first].tags.outfits)
                    && (p.tags.hairstyles.is_none() || p.tags.hairstyles==r.parts[first].tags.hairstyles)).then_some(i)
            }).collect::<Vec<_>>();
            // Some VRMs export a weighted toe chain but omit its humanoid mapping.
            // Only a descendant that drives actual backing vertices can be inferred.
            let toe=if let Some(&j)=r.bones.get(t) {j} else {
                inferred_toe(r,world,foot,&backing)?
            };
            if !desc(toe,foot,&r.parents){return None;}
            let mut back=Vec::new();let mut shoe=Vec::new();
            let branch=(0..r.parents.len()).map(|j|if desc(j,toe,&r.parents){2}else if desc(j,foot,&r.parents){1}else{0}).collect::<Vec<_>>();
            for (i,p) in r.parts.iter().enumerate(){
                let is_shoe=parts.contains(&i);
                if !is_shoe && !backing.contains(&i) {continue;}
                let Some(sk)=p.skin else{continue};
                let joints=&r.skins[sk].joints;
                let posed=r.posed_part(p,&r.weights,&palettes,world).0;
                let mut seen=std::collections::HashSet::new();
                for &v in &p.indices{
                    let v=v as usize; let pos=r.unscaled(posed[v]);
                    if !pos.is_finite()||!seen.insert((pos*100_000.).round().as_ivec3()){continue;}
                    let(mut a,mut b)=(0.,0.);
                    for (j,w) in p.joint_weights(v).filter(|(_,w)|*w>0.){
                        let joint=joints[j as usize];
                        match branch[joint]{2=>b+=w,1=>a+=w,_=>{}}
                    }
                    if a+b<0.7{continue;}
                    if is_shoe{shoe.push(pos);}else{back.push(Sample{p:pos,ankle:a,toe:b});}
                }
            }
            let (axis,angle,toe_pitch,sole_shift,clearance,toe_y)=fit(world[foot].w_axis.truncate(),world[toe].w_axis.truncate(),&back,&shoe)?;
            let bend=Bend::calibrate(world[foot].w_axis.truncate(),world[toe].w_axis.truncate(),&back,&shoe,clearance);
            let (bend,angle,toe_pitch,toe_y,sole_shift)=match bend{
                Some((b,y))=>(Some(b),b.angle,b.pitch,b.drop,y),
                None=>(None,angle,toe_pitch,toe_y,sole_shift),
            };
            let forward=Vec3::Y.cross(axis);
            let min=back.iter().map(|s|s.p.dot(forward)).reduce(f32::min)?;
            let max=back.iter().map(|s|s.p.dot(forward)).reduce(f32::max)?;
            let plane=shoe.iter().map(|p|p.y).reduce(f32::min)?-sole_shift;
            pads.push((plane,forward,min,max-min,toe_load(&back,forward)));
            let rot=hands::rotation(world[foot]);
            sides.push(Side{bend,#[cfg(test)] backing,foot,toe,axis_local:rot.inverse()*axis,angle,toe_pitch,sole_shift,clearance,toe_y});
        }
        let sides:[Side;2]=sides.try_into().ok()?;
        if (sides[0].angle-sides[1].angle).abs()>9f32.to_radians() || (sides[0].sole_shift-sides[1].sole_shift).abs()>0.012{return None;}
        let shift=sides[0].sole_shift.max(sides[1].sole_shift); // do not push either sole through the common ground
        let mut shapes:Vec<(usize,usize)>=Vec::new();
        if sides[0].bend.is_some()!=sides[1].bend.is_some(){return None;}
        {
            // Bake the correction once in the fully posed skin space. The
            // runtime uses the same ankle and toe transforms, also on return.
            let mut local=r.rest.clone();
            Self::pose_joints(&sides,r,&mut local,world,1.);
            let posed=r.world(&local);
            let flat=r.skins.iter().map(|s|s.joints.iter().zip(&s.inverse)
                .map(|(&j,&m)|posed[j]*m).collect::<Vec<_>>()).collect::<Vec<_>>();
            let mut pending=Vec::new();
            for (i,p) in r.parts.iter().enumerate(){
                if parts.contains(&i){continue;}
                let Some(sk)=p.skin else{continue};
                let joints=&r.skins[sk].joints;
                let branch=joints.iter().map(|&j|sides.iter().position(|s|Some(j)==r.parents[s.foot] || desc(j,s.foot,&r.parents))).collect::<Vec<_>>();
                let mut offsets=Vec::new();
                for v in 0..p.positions.len(){
                    let Some(side)=p.joint_weights(v).find_map(|(j,w)|if w>0. {branch[j as usize]}else{None}) else{continue};
                    let mut skin=Mat4::ZERO;
                    for (j,w) in p.joint_weights(v).filter(|(_,w)|*w>0.){skin+=palettes[sk][j as usize]*w;}
                    let pos=skin.transform_point3(p.positions[v]);
                    // Include the adjacent shin triangles even where the foot
                    // influence reaches zero. Both layers share this field.
                    let (plane,forward,lo,length,load)=pads[side];
                    let (mut delta,basis,point)=if let Some(b)=sides[side].bend {
                        if pos.y>b.ankle.y+b.span {continue;}
                        let d=b.offset(pos);
                        (d,skin,pos+d)
                    }else{
                        if pos.y>world[sides[side].foot].w_axis.y+length*0.5 {continue;}
                        let mut matrix=Mat4::ZERO;
                        for (j,w) in p.joint_weights(v).filter(|(_,w)|*w>0.){matrix+=flat[sk][j as usize]*w;}
                        (Vec3::ZERO,matrix,matrix.transform_point3(p.positions[v]))
                    };
                    let along=(pos.dot(forward)-lo)/length;
                    // Do not pull distant accessories down toward the sole.
                    let extent=((0.70-(along-0.5).abs())*10.).clamp(0.,1.);
                    let edge=((along-0.5).abs()*5.-1.).clamp(0.,1.);
                    let range=pad_range(length);
                    let distal = ((along - 0.65) / 0.20).clamp(0., 1.);
                    let edge = edge * (1. - distal * (1. - load));
                    delta.y+=extent*extent*(3.-2.*extent)*edge*edge*(3.-2.*edge)*pad_delta(point.y-plane,range);
                    if delta.length_squared()<1e-14{continue;}
                    let local=basis.inverse().transform_vector3(delta);
                    if !local.is_finite(){return None;}
                    if offsets.is_empty(){offsets.resize(p.positions.len(),Vec3::ZERO);}
                    offsets[v]=local;
                }
                if !offsets.is_empty(){pending.push((i,offsets));}
            }
            if pending.is_empty() && sides[0].bend.is_some(){return None;}
            // The import bounds pass can already have cached the pre-morph buffers.
            #[cfg(ani_dx12)]
            let _=r.gpu_skin.take();
            for (i,offsets) in pending{
                let p=&r.parts[i];
                let idx=if let Some(&(_,idx))=shapes.iter().find(|&&(n,_)|n==p.node){idx}else{
                    let idx=r.weights[p.node].len().max(r.parts.iter().filter(|q|q.node==p.node).map(|q|q.morphs.len()).max().unwrap_or(0));
                    shapes.push((p.node,idx));r.weights[p.node].resize(idx+1,0.);idx
                };
                let p=&mut r.parts[i];
                p.morphs.resize_with(idx,||std::sync::Arc::from([]));
                p.morphs.push(offsets.into());
            }
        }
        let samples=|i:usize|{
            let p=&r.parts[i];
            let points=r.posed_part(p,&r.weights,&palettes,world).0;
            let mut used=vec![false;points.len()];
            let mut out=Vec::new();
            for tri in p.indices.chunks_exact(3){
                let mut center=Vec3::ZERO;
                for &v in tri{
                    let j=v as usize;
                    if !used[j]{out.push(points[j]);used[j]=true;}
                    center+=points[j];
                }
                out.push(center/3.);
            }
            out
        };
        let covers=|a:&Option<Vec<String>>,b:&Option<Vec<String>>|a.is_none() || a==b;
        let mut redundant=Vec::new();
        let spans=pads[0].3.min(pads[1].3);
        let tolerance=(0.16*spans).clamp(0.026,0.036)*r.scale;
        let ankle=sides.iter().map(|s|r.scaled(world[s.foot].w_axis.truncate()).y)
            .fold(f32::NEG_INFINITY,f32::max);
        let both_feet=|part:&super::Primitive|{
            let Some(sk)=part.skin else{return false};
            let mut feet=[false;2];
            for &v in &part.indices{
                for (joint,w) in part.joint_weights(v as usize){
                    if w<0.5 {continue;}
                    for (k,side) in sides.iter().enumerate(){
                        if desc(r.skins[sk].joints[joint as usize],side.foot,&r.parents){feet[k]=true;}
                    }
                }
                if feet==[true,true]{return true;}
            }
            false
        };
        for (i,p) in r.parts.iter().enumerate().filter(|(_,p)|p.synthetic_inner){
            if !both_feet(p){continue;}
            let mut shell=None;
            for (j,skin) in r.parts.iter().enumerate(){
                if skin.synthetic_inner || !skin.opaque_backing || skin.skin.is_none()
                    || matches!(skin.tags.role,Role::Stockings|Role::Footwear|Role::Hair)
                    || !(skin.tags.role==Role::Skin || skin.skin_material_rank>0 || hints.get(j)==Some(&true)
                        || (verified.contains(&(j,0)) && verified.contains(&(j,1))))
                    || !covers(&skin.tags.outfits,&p.tags.outfits) || !covers(&skin.tags.hairstyles,&p.tags.hairstyles){continue;}
                if both_feet(skin) && covered(shell.get_or_insert_with(||samples(i)),&samples(j),tolerance,ankle){
                    redundant.push(i);break;
                }
            }
        }
        for i in redundant {r.parts[i].tags.outfits=Some(Vec::new());}
        Some(Self{sides,parts,shift,shapes})
    }
    fn pose_joints(sides:&[Side;2],r:&Rig,local:&mut [Trs],world:&[Mat4],t:f32){
        for side in sides{
            if side.bend.is_some(){continue;}
            let axis=(hands::rotation(world[side.foot])*side.axis_local).normalize_or_zero();
            if axis.length_squared()<0.99{continue;}
            let ankle=Quat::from_axis_angle(axis,side.angle*t);
            let toe=Quat::from_axis_angle(axis,side.toe_pitch*t);
            // The toe's parent rotates with the ankle. Express the residual in the ORIGINAL
            // parent frame, rather than flattening every descendant or inventing a toe pivot.
            hands::world_delta(r,local,world,side.foot,ankle);
            hands::world_delta(r,local,world,side.toe,ankle.inverse()*toe);
            if let Some(parent)=r.parents[side.toe].filter(|_|side.toe_y!=0.) {
                let delta=world[parent].inverse().transform_vector3(ankle.inverse()*(Vec3::Y*(side.toe_y*t)));
                if delta.is_finite(){local[side.toe].t+=delta;}
            }
        }
    }
    pub(super) fn apply(&self,r:&Rig,state:&Companion,local:&mut [Trs],world:&mut Vec<Mat4>,weights:&mut [Vec<f32>],support:f32){
        let stance=r.wear.pose.stance().clamp(0.,1.);
        let t=(stance*stance*(3.-2.*stance)*support).clamp(0.,1.);
        if t<=0. || self.parts.iter().any(|&i|!r.parts[i].tags.visible(state)){return;}
        // Work in the live local pose, before leg grabs, grounding and correctives. All downstream
        // skin / pick / IK paths therefore see the same ankle positions and orientations.
        for &(node,idx) in &self.shapes {weights[node].resize(idx+1,0.);weights[node][idx]=t;}
        Self::pose_joints(&self.sides,r,local,world,t);
        let root_delta=r.basis.inverse().transform_vector3(Vec3::Y*(self.shift*t));
        for &i in &r.order{if r.parents[i].is_none(){local[i].t+=root_delta;}}
        r.world_into(local,world);
    }
    pub(super) fn report(&self)->serde_json::Value{
        serde_json::json!({"angles_deg":self.sides.each_ref().map(|s|s.angle.to_degrees()),
            "toe_shift_mm":self.sides.each_ref().map(|s|s.toe_y*1000.),
            "toe_pitch_deg":self.sides.each_ref().map(|s|s.toe_pitch.to_degrees()),
            "heel_rise_mm":self.sides.each_ref().map(|s|s.clearance*1000.),"stance_offset_mm":self.shift*1000.})
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn thin_toes_keep_their_upper_surface_under_load() {
        let load = |height: f32, scale: f32| {
            let samples = [Vec3::ZERO, Vec3::Z * 0.18, Vec3::new(0., height, 0.19)]
                .map(|p| Sample { p: p * scale, ankle: 0., toe: 1. });
            toe_load(&samples, Vec3::Z)
        };
        assert_eq!(load(0.018, 1.), 0.);
        assert_eq!(load(0.018, 0.9), 0.);
        assert_eq!(load(0.034, 1.), 1.);
        assert!((0.01..0.99).contains(&load(0.023, 1.)));
    }

    fn fixture(rise:f32,hole:bool)->(Vec<Sample>,Vec<Vec3>){
        let mut backing=Vec::new();let mut shoe=Vec::new();
        for x in [-0.025,0.,0.025]{for i in 0..22{
            let z=i as f32*0.01-0.04;let amount=(1.-(z+0.04)/0.14).clamp(0.,1.);
            let pos=Vec3::new(x,0.004+rise*amount,z);
            if !hole{backing.push(Sample{p:pos,ankle:1.,toe:0.});}
            shoe.push(Vec3::new(x,0.,z));
        }}
        (backing,shoe)
    }
    #[test]
    fn inner_surface_requires_both_sides_and_full_length(){
        let points=[Vec3::ZERO,Vec3::X,Vec3::Y,Vec3::Z];
        assert!(!covered(&points,&points[..3],0.024,0.));
        assert!(covered(&points,&points.map(|v|v+Vec3::X*0.008),0.024,0.));
        assert!(!covered(&points,&points.map(|v|v+Vec3::X*0.04),0.024,0.));
    }
    #[test]
    fn loaded_pad_preserves_contact_layer_order_and_upper_surface(){
        for range in [0.020,0.025,0.030] {
            let map=|h| h+pad_delta(h,range);
            assert_eq!(map(0.),0.);
            assert_eq!(map(range),range);
            assert!(map(0.006)<0.0035);
            for i in -50..400 {
                let h=i as f32*0.0001;
                assert!(map(h+0.0001)>map(h));
            }
        }
    }
    #[test] fn calibrated_pair_support_and_false_positives(){
        let ankle=Vec3::new(0.,0.092,0.);let toe=Vec3::new(0.,0.015,0.125);
        let (p,s)=fixture(0.046,false);let (axis,angle,tp,shift,rise,_)=fit(ankle,toe,&p,&s).unwrap();
        assert_eq!(tp,0.,"no weighted toes: do not invent articulation");
        assert!((5. ..35.).contains(&angle.to_degrees()) && rise>0.015);
        let rot=Quat::from_axis_angle(axis,angle);let lowest=p.iter().map(|s|(ankle+rot*(s.p-ankle)).y+shift).reduce(f32::min).unwrap();
        assert!(lowest.abs()<1e-5);
        let (p,s)=fixture(0.,false);assert!(fit(ankle,toe,&p,&s).is_none());
        let (p,s)=fixture(0.046,true);assert!(fit(ankle,toe,&p,&s).is_none());
        let (p,s)=fixture(0.046,false);assert!(fit(ankle,ankle,&p,&s).is_none());
        let shifted=Vec3::new(7.,3.,-4.);let moved=p.iter().map(|s|Sample{p:s.p+shifted,..*s}).collect::<Vec<_>>();
        let translated=s.iter().map(|v|*v+shifted).collect::<Vec<_>>();
        let (_,angle2,_,shift2,_,_)=fit(ankle+shifted,toe+shifted,&moved,&translated).unwrap();
        assert!((angle-angle2).abs()<0.0002&&(shift-shift2).abs()<0.0002);
    }
    #[test]
    #[ignore="explicit local high-heel avatar; isolated posed model, no UI"]
    fn heel_runtime_probe(){
        let path=std::env::var("OPENANIMATES_SHOE_PROBE_ASSET").expect("select a real high-heel fixture explicitly");
        let mut rig=Rig::open_for_window(std::path::Path::new(&path),true).unwrap();
        let state=Companion::default();
        let p=rig.heel_pose.as_ref().expect("expected actual calibrated high heel");
        println!("heel calibration: {}",p.report());
        let neutral=rig.world(&rig.rest);let mut untouched=neutral.clone();p.apply(&rig,&state,&mut rig.rest.clone(),&mut untouched,&mut rig.weights.clone(),1.);
        assert_eq!(untouched,neutral);
        // Fitted live samples, not only spring booleans. One anatomical leg, its actual lengths,
        // its pole and its foot orientation; the other leg remains untouched.
        assert!(rig.wear.acquire_shoe(0));
        for _ in 0..8{rig.wear.advance(1./60.);}
        let mut local=rig.rest.clone();let mut lifted=neutral.clone();
        let chain=rig.foot_chain(0).unwrap().0;
        lift(&rig,&mut local,&mut lifted,0,rig.wear.pose.lift(0));
        assert_eq!(rig.wear.pose.stance(),0.);
        let pos=|m:&[Mat4],i:usize|m[i].w_axis.truncate();
        let leg=pos(&neutral,chain[0]).distance(pos(&neutral,chain[1]))+pos(&neutral,chain[1]).distance(pos(&neutral,chain[2]));
        let front=rig.body(&neutral).unwrap().front;
        let knee_advance=(pos(&lifted,chain[1])-pos(&neutral,chain[1])).dot(front);
        let rise=pos(&lifted,chain[2]).y-pos(&neutral,chain[2]).y;
        println!("single shoe gesture: ankle rise {:.2} mm; knee forward {:.2} mm",1000.*rise,1000.*knee_advance);
        assert!(rise>0.035*leg && rise<0.08*leg && knee_advance>0.015*leg);
        for pair in chain.windows(2){assert!((pos(&neutral,pair[0]).distance(pos(&neutral,pair[1]))-pos(&lifted,pair[0]).distance(pos(&lifted,pair[1]))).abs()<0.00015);}
        assert!(hands::rotation(lifted[chain[2]]).angle_between(hands::rotation(neutral[chain[2]]))<0.002);
        for i in rig.foot_chain(1).unwrap().0{assert_eq!(lifted[i],neutral[i]);}
        for _ in 0..45{rig.wear.advance(1./60.);}
        assert!(rig.wear.acquire_shoe(1));
        for _ in 0..120{rig.wear.advance(1./60.);}
        let mut flat_weights=rig.weights.clone();let mut off=neutral.clone();rig.heel_pose.as_ref().unwrap().apply(&rig,&state,&mut rig.rest.clone(),&mut off,&mut flat_weights,1.);
        let mut flat=true;let p=rig.heel_pose.as_ref().unwrap();
        for side in &p.sides{flat &= if side.bend.is_some(){!p.shapes.is_empty() && p.shapes.iter().all(|&(n,i)|flat_weights[n][i]>0.999)}else{hands::rotation(off[side.foot]).angle_between(hands::rotation(neutral[side.foot]))>0.065};}
        assert!(flat);
        // Independent acceptance: skin the actual submitted model twice using its inverse bind
        // matrices and real bone weights; compare the bottom of heel and forefoot to the shoe floor.
        let palettes=|world:&[Mat4]|rig.skins.iter().map(|s|s.joints.iter().zip(&s.inverse).map(|(&j,&m)|world[j]*m).collect::<Vec<_>>()).collect::<Vec<_>>();
        let before=palettes(&neutral);let after=palettes(&off);
        for side in &p.sides{
            let ankle=neutral[side.foot].w_axis.truncate();let toe=neutral[side.toe].w_axis.truncate();
            let fwd=((toe-ankle)*Vec3::new(1.,0.,1.)).normalize();
            let mut xyz=Vec::new();let mut footwear_floor=f32::INFINITY;
            for (i,part) in rig.parts.iter().enumerate(){
                let shoe=rig.wear.kind(i)==Some(Kind::Footwear);
                if !shoe && !side.backing.contains(&i){continue;}
                let Some(sk)=part.skin else{continue};
                let base=rig.posed_part(part,&rig.weights,&before,&neutral).0;let flat=rig.posed_part(part,&flat_weights,&after,&off).0;
                let mut seen=std::collections::HashSet::new();
                for &vi in &part.indices{let vi=vi as usize;let q=rig.unscaled(base[vi]);
                    if !seen.insert((q*100_000.).round().as_ivec3()) || part.joint_weights(vi).filter(|(j,_)|desc(rig.skins[sk].joints[*j as usize],side.foot,&rig.parents)).map(|(_,w)|w).sum::<f32>()<0.7{continue;}
                    if shoe{footwear_floor=footwear_floor.min(q.y);}else{xyz.push(((q-ankle).dot(fwd),rig.unscaled(flat[vi]).y));}
                }
            }
            xyz.sort_by(|a,b|a.0.total_cmp(&b.0));let lo=xyz[xyz.len()/60].0;let hi=xyz[xyz.len()-1-xyz.len()/60].0;
            let low=|a:f32,b:f32|{let mut v=xyz.iter().filter(|(x,_)|*x>=lo+(hi-lo)*a&&*x<=lo+(hi-lo)*b).map(|(_,y)|*y).collect::<Vec<_>>();v.sort_by(f32::total_cmp);v[(v.len()-1)/16]};
            let gap=low(0.01,0.28)-low(0.58,0.85);let clearance=xyz.iter().map(|(_,y)|*y).reduce(f32::min).unwrap()-footwear_floor;
            println!("heel/actual_geometry heel-minus-forefoot={:.3}mm backing-minus-shoe-ground={:.3}mm",gap*1000.,clearance*1000.);
            assert!(gap.abs()<0.006 && clearance.abs()<0.006,"actual skinned geometry did not flatten or meet authored floor");
        }
        // Distal toe pitch follows its bounded independently fitted target; re-equipping restores the authored rig.
        for side in &p.sides{if side.bend.is_some(){assert!(side.toe_pitch.abs()<=5f32.to_radians());continue;}assert!((hands::rotation(off[side.toe]).angle_between(hands::rotation(neutral[side.toe]))-side.toe_pitch.abs()).abs()<0.002);}
        rig.wear.equip_shoe(0);rig.wear.equip_shoe(1);for _ in 0..120{rig.wear.advance(1./60.);}
        let mut restored=neutral.clone();rig.heel_pose.as_ref().unwrap().apply(&rig,&state,&mut rig.rest.clone(),&mut restored,&mut rig.weights.clone(),1.);
        assert_eq!(restored,neutral);
    }
}

#[cfg(test)]
mod submission_probe {
    use super::*;
    use super::super::super::{frame::FrameCache, nylon::Simulator, scene::{Model,View}};
    use std::collections::{HashMap, HashSet};
    use eframe::egui::{self, Pos2,Rect,Vec2};
    type Key=(usize,usize);
    struct Vertex { side:usize, backing:bool, along:f32 }
    // Read the same GPU bind/morph/section buffers as avatar.hlsl::deform,
    // before view rotation. This is a submission check, not a GPU readback.
    #[cfg(ani_dx12)]
    fn submitted_gpu(g:&super::super::super::gpu_skin::Frame,part:usize,vi:usize)->Option<Vec3>{
        if !g.eligible[part]{return None}
        let at=*g.owner.parts[part].ids.get(vi)? as usize; let a=&g.owner.texels[at..];
        let xyz=|v:[f32;4]|Vec3::new(v[0],v[1],v[2]);
        let mut p=xyz(a[0]);
        for m in 0..a[1][3] as usize{
            let w=g.dynamic[a[6][0] as usize+m][0];
            if w.abs()>0.0001{p+=w*xyz(g.owner.texels[a[0][3] as usize+2*m]);}
        }
        let mut sp=Vec3::ZERO;
        for g0 in [2,4] {for j in 0..4{
            let w=a[g0+1][j]; if w>0. {
                let b=a[g0][j] as usize;
                let cols=g.dynamic[b..b+4].try_into().unwrap();
                sp+=w*Mat4::from_cols_array_2d(cols).transform_point3(p);
            }
        }}
        let mut model=(sp-xyz(g.center))*g.center[3];
        let info=g.dynamic[g.table+part];
        if info[0]>0.{
            let slot=g.owner.sections[part].0.slot[vi] as usize;
            model+=xyz(g.dynamic[info[0] as usize+info[1] as usize*slot]);
        }
        Some(model)
    }
    fn measure(r:&Rig,m:&Model,vertices:&HashMap<Key,Vertex>,bounds:&[(f32,f32);2],contact:bool)->([Vec<f32>;2],f32){
        let mut seen:HashSet<Key>=HashSet::new();
        if r.wear.pose.stance()>0.999 {
            if let Ok(path)=std::env::var("ANI_TEST_SOLE_DUMP"){
                use std::io::Write;
                let mut out=std::io::BufWriter::new(std::fs::File::create(path).unwrap());
                let mut extent=[f32::INFINITY,f32::NEG_INFINITY];
                let side=&r.heel_pose.as_ref().unwrap().sides[0];
                for (face,meta) in m.faces().iter().zip(&m.fragment_faces){
                    let points=face.vertices.map(|p|r.unscaled(p));
                    if points.iter().any(|p|p.y>0.22 || p.x<0.){continue;}
                    write!(out,"{}",meta.part).unwrap();
                    for p in points{
                        write!(out," {} {} {}",p.x,p.y,p.z).unwrap();
                        if let Some(b)=side.bend {
                            let z=p.dot(b.fwd);
                            extent[0]=extent[0].min(z);extent[1]=extent[1].max(z);
                        }
                    }
                    writeln!(out).unwrap();
                }
                if side.bend.is_some(){
                    let ratio=(extent[1]-extent[0])/(bounds[0].1-bounds[0].0);
                    println!("bare to shod projected foot length ratio {ratio}");
                    assert!(ratio>0.95,"toe folded under foot");
                }
            }
        }
        let mut y:[Vec<Vec<f32>>;2]=[vec![vec![];10],vec![vec![];10]];let mut floor=f32::INFINITY;
        #[cfg(ani_dx12)]let (mut checked,mut max_mm)=(0,0f32);
        for (f,meta) in m.faces().iter().zip(&m.fragment_faces){
            assert!(meta.blend.is_none() || !meta.ids.iter().any(|id|vertices.contains_key(&(meta.part,*id))),"probe expects idle unsubdivided feet");
            for (p,&id) in f.vertices.iter().zip(&meta.ids){
                let k=(meta.part,id);let Some(v)=vertices.get(&k) else{continue};
                if !seen.insert(k){continue}
                #[cfg(ani_dx12)]if let Some(gp)=submitted_gpu(m.gpu_skin.as_ref().expect("DX12 frame"),meta.part,id){
                    max_mm=max_mm.max(p.distance(gp)/r.scale*1000.); checked+=1;
                }
                let py=r.unscaled(*p).y;
                if !v.backing{floor=floor.min(py);continue}
                let (lo,hi)=bounds[v.side];
                let bin=(((v.along-lo)/(hi-lo)*10.).floor() as i32).clamp(0,9) as usize;
                y[v.side][bin].push(py);
            }
        }
        #[cfg(ani_dx12)]{println!("submitted texture-buffer skin: {checked} points, max vs posed faces {max_mm:.3}mm");assert!(checked>100&&max_mm<0.7);}
        (y.map(|bins|bins.into_iter().map(|mut bin|{assert!(!bin.is_empty());bin.sort_by(f32::total_cmp);if contact {bin[0]} else {bin[bin.len()/20]}}).collect()),floor)
    }
    #[test] #[ignore="explicit local avatar: verify posed geometry and handoff, no desktop window"]
    fn tryon_mita_submitted_geometry_matches_handoff(){
        let path=std::env::var("OPENANIMATES_SHOE_PROBE_ASSET").expect("explicit local fixture");
        let mut rig=Rig::open_for_window(std::path::Path::new(&path),true).unwrap();
        rig.upload(&egui::Context::default()).unwrap();
        let state=Companion::default();let mut cache=FrameCache::default();let mut sim=Simulator::default();
        let mut view=View::new(Rect::from_min_size(Pos2::ZERO,Vec2::new(900.,940.)),state.distance_scale(),crate::Pose::Front);
        view.turn(&state,rig.turn_pivot(&state));
        assert!(rig.wear.acquire_shoe(0) && rig.wear.acquire_shoe(1));
        for _ in 0..90 {rig.wear.advance(1./60.);}
        cache.invalidate();
        let flat=cache.prepare_nylon(&rig,&state,None,None,None,view,None,Some(&mut sim)).0.model.feet;
        rig.wear.pose.set_equip_preview(1,true);
        for _ in 0..24 {rig.wear.advance(1./60.);}
        cache.invalidate();
        let (frame,_,_)=cache.prepare_nylon(&rig,&state,None,None,None,view,None,Some(&mut sim));
        let m=&frame.model;
        let delta=m.feet[1].unwrap().0-flat[1].unwrap().0;
        let rise=delta.y/rig.scale;
        assert!(rise>0.012 && rise<0.06,"unilateral pre-equip lift not gentle: {rise} m");
        assert!(m.feet[0].unwrap().0.distance(flat[0].unwrap().0)/rig.scale<0.0005);
        assert!(m.feet_ungestured[1].unwrap().0.distance(flat[1].unwrap().0)/rig.scale<0.0007);
        assert!(m.equip_shell[0].is_empty() && m.equip_shell[1].len()>100);
        assert!(m.shoe_sides.is_empty(),"preview must never submit the hidden shoe for drawing/picking");
        let expected=m.equip_shell[1].clone();let lift=rig.wear.pose.lift(1);
        // Handoff without elapsed time: original on-body faces are the same material-order
        // samples the detached overlay used immediately before commit.
        rig.wear.equip_shoe(1);rig.wear.advance(0.);
        cache.invalidate();
        let (frame,_,_)=cache.prepare_nylon(&rig,&state,None,None,None,view,None,Some(&mut sim));
        let shown=frame.model.extract_wearable_side(Kind::Footwear,Some(1)).unwrap();
        let verts=shown.faces().iter().flat_map(|f| f.vertices).collect::<Vec<_>>();
        assert_eq!(expected.len(),verts.len());
        let worst=expected.iter().zip(&verts).map(|(a,b)|a.distance(*b)/rig.scale).fold(0.,f32::max);
        assert!(worst<0.0007,"snapping overlay diverged from submitted geometry by {worst} m");
        assert!((lift-rig.wear.pose.lift(1)).abs()<0.00001);
        let mut last=lift;
        for _ in 0..90{rig.wear.advance(1./60.);let x=rig.wear.pose.lift(1);assert!(x<=last+0.0001);last=x;}
        assert_eq!(last,0.);
        println!("try-on on submitted avatar: right ankle +{:.2}mm, {} exact fitted triangle corners, max handoff error {:.3}mm",rise*1000.,verts.len(),worst*1000.);
    }
    #[test] #[ignore="explicit local high-heel calibration asset; loads renderer without opening a window"]
    fn heel_submitted_frame_probe(){ check_submission(false); }

    #[test]
    #[ignore="explicit local avatar: measure anatomical contact patches on the submitted geometry"]
    fn plantar_contact_probe(){ check_submission(true); }

    fn check_submission(contact:bool){
        let path=std::env::var("OPENANIMATES_SHOE_PROBE_ASSET").expect("explicit local fixture");
        let mut rig=Rig::open_for_window(std::path::Path::new(&path),true).unwrap();
        rig.upload(&egui::Context::default()).unwrap();
        let state=Companion::default(); let mut cache=FrameCache::default(); let mut nylon=Simulator::default();
        let mut view=View::new(Rect::from_min_size(Pos2::ZERO,Vec2::new(900.,940.)),state.distance_scale(),crate::Pose::Front);
        view.turn(&state,rig.turn_pivot(&state));
        let p=rig.heel_pose.as_ref().expect("expected separable measured heel");println!("Heel correction {}",p.report());
        let world=rig.world(&rig.rest);let palettes=rig.skins.iter().map(|s|s.joints.iter().zip(&s.inverse).map(|(&j,&m)|world[j]*m).collect::<Vec<_>>()).collect::<Vec<_>>();
        let mut which=HashMap::new();let mut bounds=[(f32::INFINITY,f32::NEG_INFINITY);2];
        for (side,s) in p.sides.iter().enumerate(){
            let ankle=world[s.foot].w_axis.truncate();let toe=world[s.toe].w_axis.truncate();
            let fwd=((toe-ankle)*Vec3::new(1.,0.,1.)).normalize();
            for (i,part) in rig.parts.iter().enumerate(){
                let shoe=rig.wear.kind(i)==Some(Kind::Footwear);
                // An isolated stocking can be the only authored foot. In the
                // bare inspection also track the actual retained inner mesh.
                let inner=part.synthetic_inner && std::env::var_os("ANI_TEST_BARE").is_some()
                    && std::env::var("ANI_TEST_COVER_LAYER").ok().and_then(|v|v.parse::<usize>().ok())
                        .and_then(|id|rig.parts.get(id)).is_some_and(|outer|
                            part.node==outer.node && part.indices==outer.indices);
                if !shoe && !inner && !s.backing.contains(&i){continue;}
                let Some(sk)=part.skin else{continue};let base=rig.posed_part(part,&rig.weights,&palettes,&world).0;
                for &vi in &part.indices{let vi=vi as usize;if which.contains_key(&(i,vi)){continue}
                    if part.joint_weights(vi).filter(|(j,_)|desc(rig.skins[sk].joints[*j as usize],s.foot,&rig.parents)).map(|(_,w)|w).sum::<f32>()<0.7{continue;}
                    let q=rig.unscaled(base[vi]);let along=(q-ankle).dot(fwd);
                    which.insert((i,vi),Vertex{side,backing:!shoe,along});
                    if !shoe{bounds[side].0=bounds[side].0.min(along);bounds[side].1=bounds[side].1.max(along);}
                }
            }
        }
        let capture=|r:&Rig,c:&mut FrameCache,n:&mut Simulator|{
            let (f,_,_)=c.prepare_nylon(r,&state,None,None,None,view,None,Some(n));
            #[cfg(ani_dx12)]{
                use super::super::super::{surface_gl::Geometry,gpu_skin::VALIDATED};
                use std::sync::atomic::Ordering;
                // The native renderer normally flips this after its validation draw. Build its
                // subsequent indexed layout here, without opening a desktop overlay. No GPU readback.
                let saved=VALIDATED.swap(true,Ordering::Relaxed);
                let rect=Rect::from_min_size(Pos2::ZERO,Vec2::new(900.,940.));
                let geometry=Geometry::new(&f.model,f.faces(),r.fragments.as_ref().unwrap(),view,rect,Default::default());
                VALIDATED.store(saved,Ordering::Relaxed);
                let (indices,rows)=geometry.heel_test_stream();
                assert!(!indices.is_empty(),"expected actual indexed rather than expanded stream");
                // On half of a shared material the retained shoe uses CPU rows (skin key -1),
                // so the bone-palette check below alone cannot establish that the opposite shoe
                // really disappeared. Compare the projected triangle multiset, including CPU rows,
                // to the actual color draw ranges and referenced index-buffer rows.
                let corner=|x:f32,y:f32| ((x*100_000.).round() as i32,(y*100_000.).round() as i32);
                for part in 0..r.parts.len(){
                    if r.wear.kind(part)!=Some(Kind::Footwear){continue;}
                    let mut expected=Vec::new();
                    for face in f.faces(){
                        let Some(surface)=face.4 else{continue};
                        if f.model.fragment_faces[surface.source].part!=part {continue;}
                        let mut triangle=face.1.map(|p|corner((p.x-rect.left())*(2./rect.width())-1.,1.-(p.y-rect.top())*(2./rect.height())));
                        triangle.sort_unstable();expected.push(triangle);
                    }
                    let color_indices=geometry.heel_test_color_indices(part);
                    let mut actual=color_indices.chunks_exact(3).map(|ids|{
                        let mut triangle=[0,1,2].map(|j|{
                            let row=&rows[ids[j] as usize*30..];corner(row[0],row[1])
                        });
                        triangle.sort_unstable();triangle
                    }).collect::<Vec<_>>();
                    actual.sort_unstable();expected.sort_unstable();
                    assert!(actual==expected,"incorrect color index stream for footwear part {part}: {} vs {} triangles",actual.len(),expected.len());
                    println!("color draw footwear part {part}: {} exact projected triangles",actual.len());
                }
                let gpu=f.model.gpu_skin.as_ref().unwrap();
                let mut expected=HashMap::new();
                for (face,tag) in f.model.faces().iter().zip(&f.model.fragment_faces){
                    for (&vi,&pos) in tag.ids.iter().zip(&face.vertices){
                        if which.contains_key(&(tag.part,vi)){expected.insert((tag.part,vi),pos);}
                    }
                }
                let mut hits=HashSet::new();let mut max_mm=0f32;
                for &idx in indices{
                    let row=&rows[idx as usize*30..][..30];
                    if row[22]<0.{continue}
                    let part=row[24] as usize;let slot=row[25] as usize;
                    let vi=gpu.owner.sections[part].0.vertices[slot];
                    let Some(&v)=expected.get(&(part,vi)) else{continue};
                    if !hits.insert((part,vi)){continue}
                    assert_eq!(gpu.owner.parts[part].ids[vi],row[22] as u32,"submission points to wrong bind record");
                    let gp=submitted_gpu(gpu,part,vi).expect("GPU-keyed row");
                    max_mm=max_mm.max(gp.distance(v)/r.scale*1000.);
                }
                let backing=hits.iter().filter(|k|which.get(*k).is_some_and(|v|v.backing)).count();
                println!("DX12 final submit: {} indices, {} unique foot/shoe points ({} backing), max position error {:.4}mm",
                    indices.len(),hits.len(),backing,max_mm);
                assert!(backing>100&&max_mm<0.7,"foot geometry missing or changed in indexed render stream");
            }
            measure(r,&f.model,&which,&bounds,contact)
        };
        let inspect=std::env::var("ANI_TEST_TURNTABLE").ok();
        // Inspect non-interactive outfit layers using the same visibility
        // predicate as a real outfit change. Test-only, after calibration.
        let layer=std::env::var("ANI_TEST_COVER_LAYER").ok().and_then(|v|v.parse::<usize>().ok());
        if inspect.is_some() && std::env::var_os("ANI_TEST_BARE").is_some() && layer.is_some(){
            let i=layer.unwrap();
            println!("isolating skin by hiding layer {i}, role {:?}",rig.parts[i].tags.role);
            rig.parts[i].tags.outfits=Some(Vec::new());
        }
        let (before,floor)=capture(&rig,&mut cache,&mut nylon);assert!(floor.is_finite());
        assert!(rig.wear.acquire_shoe(0));
        for _ in 0..8{rig.wear.advance(1./60.);}
        cache.invalidate();let (first_lift,one_floor)=capture(&rig,&mut cache,&mut nylon);
        assert!((one_floor-floor).abs()<0.0008);
        let rise=first_lift[0][4]-before[0][4];
        let other_delta=first_lift[1].iter().zip(&before[1]).map(|(a,b)|(a-b).abs()).fold(0.,f32::max);
        println!("submitted one-foot pulse: selected sole +{:.2} mm; other changed {:.3} mm",rise*1000.,other_delta*1000.);
        assert!(rise>0.014 && other_delta<0.001);
        for _ in 0..50{rig.wear.advance(1./60.);}
        cache.invalidate();let (one,one_floor)=capture(&rig,&mut cache,&mut nylon);
        assert!((one_floor-floor).abs()<0.0008 && before.iter().flatten().zip(one.iter().flatten()).all(|(a,b)|(a-b).abs()<0.0008),"single-shoe standing foot did not remain on tiptoe");
        assert!(rig.wear.acquire_shoe(1));
        rig.wear.advance(1./60.);
        cache.invalidate();let (early,early_floor)=capture(&rig,&mut cache,&mut nylon);
        assert!(!early_floor.is_finite() && (early[0][0]-one[0][0]).abs()<0.002,"second click should not snap the heel to the floor");
        let mut phase=0;
        for tick in 0..90 {
            if let Some(prefix)=&inspect {
                let t=rig.wear.pose.stance();
                if phase<=4 && (t>=phase as f32*0.25 || tick==89){
                    cache.invalidate();
                    let (f,_,_)=cache.prepare_nylon(&rig,&state,None,None,None,view,None,Some(&mut nylon));
                    use std::io::Write;
                    let mut out=std::io::BufWriter::new(std::fs::File::create(format!("{prefix}-{phase}.txt")).unwrap());
                    let mut layers=std::collections::BTreeSet::new();
                    for (face,meta) in f.model.faces().iter().zip(&f.model.fragment_faces){
                        let points=face.vertices.map(|p|rig.unscaled(p));
                        if points.iter().any(|p|p.y>floor+0.36){continue;}
                        let stocking=rig.parts[meta.part].tags.role==Role::Stockings || layer==Some(meta.part);
                        if std::env::var_os("ANI_TEST_BARE").is_some(){assert!(!stocking);}
                        
                        layers.insert((meta.part,stocking));
                        write!(out,"{} {}",meta.part,stocking as u8).unwrap();
                        for p in points {write!(out," {} {} {}",p.x,p.y,p.z).unwrap();}
                        writeln!(out).unwrap();
                    }
                    println!("turntable phase={phase} stance={t:.4} layers={layers:?}");
                    phase+=1;
                }
            }
            rig.wear.advance(1./60.);
        }
        cache.invalidate();let (off,off_floor)=capture(&rig,&mut cache,&mut nylon);assert!(!off_floor.is_finite(),"shoes must be absent");
        for (a,b) in before.iter().zip(&off){
            println!("pad profile (mm) {:?}",b.iter().map(|v|1000.*(v-floor)).collect::<Vec<_>>());
            if contact {
                // Check contact within each anatomical pad. The outer heel rim
                // and the tips of individual toes may be curved upward.
                let lowest=|slice:&[f32]| slice.iter().copied().reduce(f32::min).unwrap()-floor;
                let gaps=[lowest(&b[..3]),lowest(&b[4..7]),lowest(&b[7..])];
                println!("support gaps mm {:?} heel / ball / toes",gaps.map(|x|x*1000.));
                assert!(gaps.iter().all(|&y|y<0.0035),"missing plantar support: {gaps:?}");
            } else {
            assert!(b[0]-floor<0.0065 && b[1]-floor<0.0025 && b[9]-floor<0.0035,
                "neither a raised heel nor a curled toe tip may mask a middle-only contact: heel gaps={:?}, fore gaps={:?}", b[..2].iter().map(|y|y-floor).collect::<Vec<_>>(), b[8..].iter().map(|y|y-floor).collect::<Vec<_>>());
            }
            assert!(b.iter().all(|v|v-floor>= -0.00075),"submitted foot penetrates original shoe floor");
            println!("world-space plantar envelope from heel to toe, mm above original shoe floor; on={:?} off={:?}",a.iter().map(|v|((v-floor)*1000.).round()).collect::<Vec<_>>(),b.iter().map(|v|((v-floor)*1000.).round()).collect::<Vec<_>>());
        }
        rig.wear.equip_shoe(1);rig.wear.advance(1./60.);
        cache.invalidate();let (early_worn,_)=capture(&rig,&mut cache,&mut nylon);
        assert!((early_worn[0][0]-off[0][0]).abs()<0.002,"putting one shoe back snapped the other heel");
        for _ in 0..90{rig.wear.advance(1./60.);}
        cache.invalidate();let (restored,ground)=capture(&rig,&mut cache,&mut nylon);
        assert!(restored.iter().flatten().zip(before.iter().flatten()).all(|(a,b)|(a-b).abs()<0.0005) && (ground-floor).abs()<0.0005);
    }
}
