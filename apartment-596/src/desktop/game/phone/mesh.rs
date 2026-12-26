//! Built once into the room index buffer. +Y is the glass, -Z the earpiece.
use super::{vec3,Vec3,GLASS,HEIGHT,WIDTH};
use crate::ui::game::interior::Vertex;
use std::f32::consts::FRAC_PI_2;

const PART:f32=94.;
const METAL:f32=2.;
const ENAMEL:f32=49.;
const DISPLAY:f32=63.;

struct Shell<'a> {
    vertices:&'a mut Vec<Vertex>,
    indices:&'a mut Vec<u32>,
}

impl Shell<'_> {
    fn vertex(&mut self,p:Vec3,n:Vec3,mat:f32,rgb:u32) {
        let [_,r,g,b]=rgb.to_be_bytes();
        let (u,v)=if mat==DISPLAY {(0.5+p.z/WIDTH,0.5-p.x/HEIGHT)} else {(0.,0.)};
        self.vertices.push([p.x,p.y,p.z,n.x,n.y,n.z,u,v,
            r as f32/255.,g as f32/255.,b as f32/255.,mat,PART,1.,1.]);
    }

    // Dimensions in millimetres. Two rounded shoulders catch the room lights
    // along the rail without a texture seam at the corners.
    fn slab(&mut self,centre:Vec3,size:Vec3,radius:f32,mat:f32,rgb:u32) {
        let half=size*0.5;
        let bevel=(half.y*0.74).min(radius*0.59).min(1.7);
        let first=self.vertices.len() as u32;
        let steps=if radius>5. {8u32} else {4};
        let count=(steps+1)*4;
        let corners=[(1.,1.),(-1.,1.),(-1.,-1.),(1.,-1.)];
        for (height,inset,slope) in [
            (-half.y,bevel,-1.),(-half.y+bevel*0.3,bevel*0.3,-0.5),(-half.y+bevel,0.,0.),
            (half.y-bevel,0.,0.),(half.y-bevel*0.3,bevel*0.3,0.5),(half.y,bevel,1.),
        ] {
            let row=self.vertices.len() as u32;
            let (ny,radial)=(slope*FRAC_PI_2).sin_cos();
            for (i,(x,z)) in corners.into_iter().enumerate() {
                let origin=centre+vec3(x*(half.x-radius),height,z*(half.z-radius));
                for j in 0..=steps {
                    let (s,c)=((i as f32+j as f32/steps as f32)*FRAC_PI_2).sin_cos();
                    let out=vec3(c,0.,s);
                    self.vertex((origin+out*(radius-inset))*0.001,out*radial+Vec3::Y*ny,mat,rgb);
                }
            }
            if row!=first {
                for j in 0..count {
                    let a=row+j;
                    let b=row+(j+1)%count;
                    self.indices.extend([a-count,a,b,a-count,b,b-count]);
                }
            }
        }
        let last=self.vertices.len() as u32-count;
        for j in 1..count-1 {
            self.indices.extend([first,first+j,first+j+1,last,last+j+1,last+j]);
        }
    }
}

pub(in crate::ui::game) fn append(vertices:&mut Vec<Vertex>,indices:&mut Vec<u32>) {
    let mut shell=Shell{vertices,indices};
    shell.slab(Vec3::ZERO,vec3(82.,8.6,161.),10.,METAL,0xa0c9c4);
    shell.slab(vec3(0.,-4.45,0.),vec3(80.4,1.1,159.4),9.2,ENAMEL,0x276366);
    shell.slab(vec3(0.,4.47,0.),vec3(80.6,1.34,159.6),9.3,ENAMEL,0x172034);
    for (x,z,length) in [(41.,-10.,17.),(-41.,-21.,11.),(-41.,-6.,11.)] {
        shell.slab(vec3(x,0.,z),vec3(1.9,3.,length),0.92,METAL,0xd7e9e2);
    }
    shell.slab(vec3(0.,5.12,-76.),vec3(15.,0.35,1.6),0.79,0.,0x080c16);
    shell.slab(vec3(-14.,5.15,-73.5),vec3(5.,0.3,5.),2.5,METAL,0x687d90);
    shell.slab(vec3(-14.,5.31,-73.5),vec3(4.,0.18,4.),2.,ENAMEL,0x071325);
    shell.slab(vec3(-14.55,5.42,-74.),vec3(0.94,0.08,0.94),0.47,ENAMEL,0x91ccea);
    shell.slab(vec3(0.,5.15,73.),vec3(21.,0.32,1.2),0.6,METAL,0x839fa9);
    let base=shell.vertices.len() as u32;
    for (x,z) in [(1.,-1.),(1.,1.),(-1.,1.),(-1.,-1.)] {
        shell.vertex(vec3(x*HEIGHT*0.5,GLASS,z*WIDTH*0.5),Vec3::Y,DISPLAY,0xffffff);
    }
    shell.indices.extend([0,1,2,0,2,3].map(|i|base+i));
    debug_assert_eq!(shell.indices.len()%3,0);
}
