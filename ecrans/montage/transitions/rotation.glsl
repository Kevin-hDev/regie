// Écrit pour Régie. License: MIT
// Un tour complet, très vite, avec le flou du mouvement ; les images s'échangent au plus fort.
vec4 transition(vec2 uv) {
	float angle = adouci(progress) * 2.0 * PI;
	float traine = .8 * pow(cloche(progress), 2.0);
	float taille = 1.0 - .3 * cloche(progress);
	float part = smoothstep(.4, .6, progress);
	float grain = alea(uv * 917.0);
	vec4 somme = vec4(0);
	for (int i = 0; i < 24; i++) {
		float a = angle + ((float(i) + grain) / 24.0 - .5) * traine;
		vec2 p = mat2(cos(a), -sin(a), sin(a), cos(a)) * (uv - .5) * taille + .5;
		somme += mix(ancien(p), nouveau(p), part);
	}
	return somme / 24.0;
}
