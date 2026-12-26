#version 330 core
in vec3 world, surface;
uniform vec3 eye;
uniform bool solid;
out vec4 color;
void main(){
    vec3 n=normalize(surface);
    float edge=pow(1.-clamp(dot(n,normalize(eye-world)),0.,1.),2.);
    float light=.48+.52*dot(n,normalize(vec3(-.2,.9,.4)));
    vec3 ice=mix(vec3(.26,.55,.72),vec3(.76,.94,1.),light);
    float opacity=solid ? 1.0 : (.47+.42*edge);
    color=vec4(mix(ice,vec3(.68,1.,1.),edge)*opacity,opacity);
}
