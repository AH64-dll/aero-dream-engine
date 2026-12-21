#version 330 core
uniform sampler2D u_scene;
uniform sampler2D u_depth;
uniform float u_density;
in vec2 uv;
out vec4 frag;
void main() {
    vec4 c = texture(u_scene, uv);
    float d = texture(u_depth, uv).r;
    // Camera's perspective near/far are fixed by OfflineRenderer, in metres.
    float dist = 0.04*120.0 / max(120.0 - d*(120.0-0.04), 0.04);
    // Keep nearby interaction geometry clear. Near-control vector uses z=1.5 m.
    float fade = (1.0-exp(-max(dist-2.5,0.0)*u_density))*0.70;
    frag = vec4(mix(c.rgb, vec3(0.50,0.73,0.74), fade),c.a);
}
