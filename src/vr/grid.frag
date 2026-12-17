#version 330 core
in vec3 world;
flat in vec3 tint;
flat in int objectId;
out vec4 color;

float grid(vec2 uv) {
    vec2 pixel = max(fwidth(uv),vec2(0.00001));
    vec2 d = abs(fract(uv-0.5)-0.5) / pixel;
    vec2 line = (1.0-smoothstep(vec2(0.0),vec2(1.3),d)) *
                (1.0-smoothstep(vec2(0.1),vec2(0.5),pixel));
    return max(line.x,line.y);
}
void main() {
    vec3 rgb = tint;
    if (objectId == 0) {
        float lines = max(grid(world.xz), 0.35*grid(2.0*world.xz));
        rgb = mix(vec3(0.035,0.06,0.09),vec3(0.24,0.46,0.56),lines);
        rgb = mix(rgb, vec3(0.06,0.105,0.17),smoothstep(5.0,18.0,length(world.xz)));
    }
    color = vec4(rgb,1.0);
}
