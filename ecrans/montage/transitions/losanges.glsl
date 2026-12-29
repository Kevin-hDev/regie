// Écrit pour Régie. License: MIT
// Une trame de losanges grandit d'un coin à l'autre.
vec4 transition(vec2 uv) {
	vec2 ici = fract((uv - .5) * 7.0) - .5;
	float retard = clamp((uv.x + 1.0 - uv.y) * .5, 0.0, 1.0);
	float taille = clamp(progress * 1.7 - retard * .7, 0.0, 1.0) * 1.05;
	return mix(getFromColor(uv), getToColor(uv), taille > 0.0 ? smoothstep(.02, -.02, abs(ici.x) + abs(ici.y) - taille) : 0.0);
}
