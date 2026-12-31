// Écrit pour Régie. License: MIT
// L'image se replie en accordéon vers la gauche.
vec4 transition(vec2 uv) {
	float t = adouci(progress), large = 1.0 - t;
	if (uv.x >= large) {
		float ombre = .55 * (1.0 - smoothstep(0.0, .18, uv.x - large)) * large * step(0.0, t - .0001);
		return vec4(getToColor(uv).rgb * (1.0 - ombre), 1);
	}
	float volet = uv.x / large * 6.0;
	float creux = abs(fract(volet * .5) * 2.0 - 1.0);
	float y = .5 + (uv.y - .5) * (1.0 + .28 * t * (1.0 - creux));
	if (y != clamp(y, 0.0, 1.0)) return vec4(getToColor(uv).rgb * .45, 1);
	vec3 image = getFromColor(vec2(uv.x / large, y)).rgb;
	float jour = mod(floor(volet), 2.0) < 1.0 ? 1.0 - .65 * t : 1.0 + .18 * t;
	return vec4(image * jour, 1);
}
