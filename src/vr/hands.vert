#version 330 core
layout(location=0) in vec3 position;
layout(location=1) in vec3 normal;
layout(location=2) in vec4 joints;
layout(location=3) in vec4 weights;
uniform mat4 bones[25], vp;
out vec3 world, surface;
void main(){
    ivec4 j=ivec4(joints);
    mat4 skin=weights.x*bones[j.x]+weights.y*bones[j.y]+weights.z*bones[j.z]+weights.w*bones[j.w];
    world=(skin*vec4(position,1.)).xyz;
    surface=mat3(skin)*normal;
    gl_Position=vp*vec4(world,1.);
}
