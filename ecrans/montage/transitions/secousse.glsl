// Écrit pour Régie. License: MIT
// La caméra tremble fort, l'image change au milieu de la secousse.
vec2 tremble(float t) { return vec2(sin(t * 47.0) + .5 * sin(t * 83.0), cos(t * 59.0) + .5 * sin(t * 101.0)); }

vec4 transition(vec2 uv) {
	float force = pow(cloche(progress), 2.0);
	vec4 somme = vec4(0);
	for (int i = 0; i < 24; i++) {
		float t = progress + ((float(i) + alea(uv * 917.0)) / 24.0 - .5) * .035;
		vec2 p = .5 + (uv - .5) * (1.0 - .14 * force) + tremble(t) * .05 * force;
		somme += progress < .5 ? ancien(p) : nouveau(p);
	}
	return somme / 24.0;
}
