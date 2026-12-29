// Écrit pour Régie. License: MIT
// Les deux images sont deux faces d'un cube qui tourne vers la gauche.
const float RECUL = 2.2;

vec4 transition(vec2 uv) {
	float angle = adouci(progress) * PI / 2.0, c = cos(angle), s = sin(angle);
	mat2 retour = mat2(c, s, -s, c);
	vec3 centre = vec3(0, 0, .5 + .7 * cloche(progress));
	vec3 oeil = vec3(0, 0, -RECUL) - centre, rayon = vec3(uv - .5, RECUL);
	oeil.xz = retour * oeil.xz;
	rayon.xz = retour * rayon.xz;
	// Face de devant : l'ancienne. Face de droite : la nouvelle.
	if (rayon.z > 0.0) {
		vec3 p = oeil + rayon * (-.5 - oeil.z) / rayon.z;
		if (max(abs(p.x), abs(p.y)) <= .5001) return vec4(getFromColor(p.xy + .5).rgb * (1.0 - .55 * (1.0 - c)), 1);
	}
	if (rayon.x < 0.0) {
		vec3 p = oeil + rayon * (.5 - oeil.x) / rayon.x;
		if (max(abs(p.z), abs(p.y)) <= .5001) return vec4(getToColor(p.zy + .5).rgb * (1.0 - .55 * (1.0 - s)), 1);
	}
	return vec4(vec3(.03 + .05 * (1.0 - uv.y)), 1);
}
