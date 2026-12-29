// Écrit pour Régie. License: MIT
// Un damier : une case sur deux se remplit, puis les autres.
vec4 transition(vec2 uv) {
	vec2 grille = (uv - .5) * 6.0;
	vec2 rang = floor(grille);
	float k = adouci(clamp(progress * 1.7 - mod(rang.x + rang.y, 2.0) * .7, 0.0, 1.0));
	float x = fract(grille.x);
	vec4 image = x < k ? getToColor(uv) : getFromColor(uv);
	image.rgb *= 1.0 - .45 * (1.0 - smoothstep(0.0, .25, x - k)) * step(k, x) * cloche(k);
	return image;
}
