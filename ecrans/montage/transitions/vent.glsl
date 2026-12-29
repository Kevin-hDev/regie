// Écrit pour Régie. License: MIT
// Un coup de vent emporte l'image en fines lanières vers la droite.
vec4 transition(vec2 uv) {
	float laniere = bruit(vec2(uv.y * 130.0, 4.0)) * .6 + bruit(vec2(uv.y * 23.0, 7.0)) * .4;
	float k = clamp(progress * 1.9 - uv.x * .45 - laniere * .45, 0.0, 1.0);
	float pousse = k * k * 1.6;
	float x = uv.x - pousse;
	if (x < 0.0) return getToColor(uv);
	vec4 somme = vec4(0);
	for (int i = 0; i < 8; i++) somme += ancien(vec2(x - float(i) * .018 * k, uv.y));
	return mix(somme / 8.0, getToColor(uv), smoothstep(.55, 1.0, k));
}
