// Écrit pour Régie. License: MIT
// Un triangle s'ouvre en faisant un tiers de tour.
vec4 transition(vec2 uv) {
	vec2 q = uv - .5;
	float a = mod(atan(q.x, q.y) - adouci(progress) * 2.0 * PI / 3.0, 2.0 * PI / 3.0) - PI / 3.0;
	return decouper(uv, length(q) * cos(a) - mix(-.03, .76, adouci(progress)));
}
