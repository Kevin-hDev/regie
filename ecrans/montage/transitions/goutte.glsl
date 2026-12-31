// Écrit pour Régie. License: MIT
// Une goutte tombe au centre : son rond s'élargit et déforme tout sur son passage.
vec4 transition(vec2 uv) {
	vec2 q = uv - .5;
	float r = length(q), d = r - mix(-.12, 1.0, progress);
	float onde = exp(-d * d * 90.0) * sin(d * 48.0) * smoothstep(0.0, .2, cloche(progress));
	vec2 p = uv - q / max(r, .001) * onde * .08;
	vec4 image = mix(nouveau(p), ancien(p), smoothstep(-.02, .02, d));
	return vec4(image.rgb + onde * .22, 1);
}
