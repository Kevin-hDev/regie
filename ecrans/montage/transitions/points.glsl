// Écrit pour Régie. License: MIT
// Des ronds naissent en haut et gonflent jusqu'à se rejoindre.
vec4 transition(vec2 uv) {
	vec2 grille = (uv - .5) * 9.0;
	vec2 ici = fract(grille) - .5;
	float retard = clamp(.5 - (floor(grille.y) + .5) / 11.0, 0.0, 1.0);
	float taille = clamp(progress * 1.8 - retard * .8, 0.0, 1.0) * .78;
	return mix(getFromColor(uv), getToColor(uv), taille > 0.0 ? smoothstep(.03, -.03, length(ici) - taille) : 0.0);
}
