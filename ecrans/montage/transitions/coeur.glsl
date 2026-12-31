// Écrit pour Régie. License: MIT
// Un cœur s'ouvre au centre : un carré sur la pointe et deux ronds.
float forme(vec2 q) {
	vec2 p = vec2(abs(q.x), q.y + .16);
	float carre = (p.x + abs(p.y) - .6) * .7071;
	return min(carre, length(p - .3) - .4243);
}

vec4 transition(vec2 uv) {
	float taille = mix(.04, 2.1, pow(progress, 1.5));
	return decouper(uv, forme((uv - .5) / taille) * taille + .02 * step(progress, 0.0));
}
