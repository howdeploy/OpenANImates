#version 330 core
uniform mat4 vp;
uniform mat4 markerModel;
uniform vec3 markerColor;
out vec3 world;
flat out vec3 tint;
flat out int objectId;

const vec2 corners[6] = vec2[6](
    vec2(-1,-1), vec2(1,-1), vec2(1,1),
    vec2(1,1), vec2(-1,1), vec2(-1,-1)
);
// xyz is the center, w is the edge length in metres.
const vec4 boxes[3] = vec4[3](
    vec4(-0.85, 0.25, -1.50, 0.50),
    vec4( 0.00, 0.50, -2.50, 1.00),
    vec4( 1.60, 0.75, -4.00, 1.50)
);
const vec3 colors[3] = vec3[3](
    vec3(0.94,0.31,0.07), vec3(0.04,0.56,0.49), vec3(0.18,0.33,0.89)
);

void main() {
    vec2 uv = corners[gl_VertexID % 6];
    objectId = gl_VertexID < 6 ? 0 : gl_InstanceID + 1;
    if (objectId == 0) {
        world = vec3(uv.x,0,uv.y) * 24.0;
        tint = vec3(0.0);
    } else {
        // Vertices 6..41 draw the calibration cubes, 42..77 a controller marker.
        int face = (gl_VertexID / 6 - 1) % 6;
        int axis = face / 2;
        float side = (face % 2 == 0) ? 1.0 : -1.0;
        vec3 local = vec3(0);
        local[axis] = side;
        local[(axis+1)%3] = uv.x;
        local[(axis+2)%3] = uv.y;
        if (gl_VertexID >= 42) {
            world = (markerModel * vec4(local * 0.5, 1.0)).xyz;
            tint = markerColor;
        } else {
            vec4 box = boxes[objectId-1];
            world = box.xyz + local * (0.5 * box.w);
            tint = colors[objectId-1];
        }
        tint *= axis == 1 ? 1.0 : (axis == 0 ? 0.48 : 0.76);
    }
    gl_Position = vp * vec4(world,1);
}
