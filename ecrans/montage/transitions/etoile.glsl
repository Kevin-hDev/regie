// Écrit pour Régie. License: MIT
// Une étoile à cinq branches s'ouvre en tournant un peu.
vec4 transition(vec2 uv) {
	vec2 q = uv - .5;
	float a = abs(mod(atan(q.x, q.y) + progress * 1.2 + PI / 5.0, 2.0 * PI / 5.0) - PI / 5.0);
	// Distance au côté qui va de la pointe (0, 1) au creux, à 36 degrés.
	vec2 creux = .5 * vec2(sin(PI / 5.0), cos(PI / 5.0));
	vec2 normale = normalize(vec2(1.0 - creux.y, creux.x));
	float d = dot(length(q) * vec2(sin(a), cos(a)), normale) - normale.y * mix(-.03, 1.7, pow(progress, 1.5));
	return decouper(uv, d);
}
