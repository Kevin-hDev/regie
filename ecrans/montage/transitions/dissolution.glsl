// Écrit pour Régie. License: MIT
// L'image s'effrite grain à grain.
vec4 transition(vec2 uv) {
	float n = mix(fractal(uv * 7.0), alea(floor(uv * 420.0)), .3);
	float d = mix(-.1, 1.1, progress) - n;
	vec4 image = mix(getFromColor(uv), getToColor(uv), smoothstep(-.02, .02, d));
	return image + vec4(vec3(.9, .8, .6) * (1.0 - smoothstep(0.0, .05, abs(d))) * .45, 0);
}
