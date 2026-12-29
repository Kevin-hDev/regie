// Écrit pour Régie. License: MIT
// La nouvelle image se pose carreau par carreau, dans le désordre.
vec4 transition(vec2 uv) {
	vec2 grille = (uv - .5) * 7.0;
	vec2 carreau = floor(grille);
	float k = adouci(clamp((progress - alea(carreau) * .6) / .4, 0.0, 1.0));
	vec2 ici = fract(grille) - .5;
	float bord = max(abs(ici.x), abs(ici.y)) - k * .5;
	if (bord >= 0.0 || k == 0.0) return getFromColor(uv);
	vec4 image = nouveau(uv - ici / 7.0 * (1.0 - k) * .5);
	return mix(image, vec4(1), (1.0 - k) * .5 + (1.0 - smoothstep(0.0, .04, -bord)) * (1.0 - k));
}
