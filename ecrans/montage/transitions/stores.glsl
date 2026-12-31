// Écrit pour Régie. License: MIT
// Des stores : les lames basculent l'une après l'autre, de haut en bas.
vec4 transition(vec2 uv) {
	float y = (1.0 - uv.y) * 10.0;
	float k = adouci(clamp(progress * 1.6 - floor(clamp(y, 0.0, 9.0)) / 9.0 * .6, 0.0, 1.0));
	float ici = fract(y);
	vec4 image = ici < k ? getToColor(uv) : getFromColor(uv);
	image.rgb *= 1.0 - .5 * (1.0 - smoothstep(0.0, .35, ici - k)) * step(k, ici) * cloche(k);
	return image;
}
