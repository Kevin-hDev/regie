// Écrit pour Régie. License: MIT
// Une aiguille fait le tour et découvre la suite.
vec4 transition(vec2 uv) {
	vec2 q = uv - .5;
	float a = fract(atan(q.x, q.y) / (2.0 * PI));
	float t = adouci(progress);
	vec4 image = a < t ? getToColor(uv) : getFromColor(uv);
	float aiguille = length(q) * abs(sin((a - t) * 2.0 * PI)) + step(.25, abs(fract(a - t + .5) - .5));
	return mix(image, vec4(1), (1.0 - smoothstep(.004, .008, aiguille)) * smoothstep(0.0, .2, cloche(progress)));
}
