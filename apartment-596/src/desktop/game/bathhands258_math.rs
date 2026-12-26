//! Deterministic, action-local coat envelopes; no renderer or audio dependency.
pub const SOAP_END:f32=1.92;
pub const RINSE_CONTACT:f32=0.60;
pub const SOAP_CLEAR:f32=1.75;
pub const CLOTH_DRY:f32=1.06;
fn ease(a:f32,b:f32,t:f32)->f32{let u=((t-a)/(b-a)).clamp(0.,1.);u*u*(3.-2.*u)}
/// Shared by the rig and coat so the spreading starts after the dispensed gel lands.
pub fn rub(t:f32)->f32{ease(0.76,1.15,t)*(1.-ease(1.53,1.80,t))}
/// [left foam, right foam, wet film, rubbing/drape blend].
/// Wet/soapy are committed only at the same timed physical contacts as before.
pub fn coat(active:Option<(usize,f32)>,soapy:bool,wet:bool,arrive:f32)->[f32;4]{
 let soap=if soapy{0.82}else{0.};
 let film=if wet{0.70}else{0.};
 match active{
  Some((1,t))=>{
   let left=ease(arrive,1.26,t);
   let right=ease(0.86,1.28,t);
   [left*0.82,right*0.82,film,rub(t)]
  }
  Some((0,t))=>{
   let left=1.-ease(0.66,1.58,t);
   let right=1.-ease(0.77,SOAP_CLEAR,t);
   [soap*left,soap*right,0.70*ease(0.42,0.97,t).max(film*(1./0.70)),0.]
  }
  Some((2,t))=>[soap,soap,0.70*(1.-ease(0.52,CLOTH_DRY,t))*if wet{1.}else{0.},0.],
  _=>[soap,soap,film,0.]
 }
}
#[cfg(test)] mod tests {
 use super::*;
 #[test] fn contact_edges(){
  let arrive=0.669;
  assert_eq!(coat(Some((1,arrive-0.01)),false,false,arrive),[0.;4]);
  let soap=coat(Some((1,1.30)),true,false,arrive);assert!(soap[0]>0.80 && soap[1]>0.80 && soap[3]>0.8);
  let kit=coat(Some((0,0.90)),true,true,arrive);assert!(kit[0]<kit[1] && kit[1]>0.50);
  let washed=coat(Some((0,SOAP_CLEAR)),false,true,arrive);assert_eq!(washed,[0.,0.,0.70,0.]);
  assert_eq!(coat(Some((2,CLOTH_DRY)),false,false,arrive),[0.;4]);
  assert_eq!(coat(Some((0,1.30)),false,true,arrive)[0],0.); // One E works without soap.
  assert_eq!(coat(None,true,true,arrive),[0.82,0.82,0.70,0.]);
 }
}
