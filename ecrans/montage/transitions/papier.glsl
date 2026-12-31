// Écrit pour Régie. License: MIT
// La feuille se déchire en deux : bord irrégulier blanc, chaque moitié part de son côté.
float dechirure(float y) { return .5 + (fractal(vec2(y * 7.0, 2.0)) - .5) * .22 + (bruit(vec2(y * 70.0, 9.0)) - .5) * .018; }

vec4 transition(vec2 uv) {
	float t = progress * progress * (3.0 - 2.0 * progress);
	float ecart = t * .85, blanc = smoothstep(0.0, .12, progress);
	float ombre = 0.0;
	for (int cote = -1; cote <= 1; cote += 2) {
		float s = float(cote), angle = -s * .14 * t;
		vec2 q = uv - vec2(.5 + s * ecart, .5 - .08 * t);
		vec2 p = mat2(cos(angle), -sin(angle), sin(angle), cos(angle)) * q + .5;
		float d = s * (p.x - dechirure(p.y));
		if (d >= 0.0 && p == clamp(p, 0.0, 1.0)) {
			float lisere = .022 + .02 * bruit(vec2(p.y * 40.0, s));
			vec3 fibre = vec3(.96, .95, .92) - .1 * bruit(p * 220.0);
			return vec4(mix(getFromColor(p).rgb, fibre, (1.0 - step(lisere, d)) * blanc), 1);
		}
		ombre = max(ombre, smoothstep(-.06, 0.0, d) * step(d, 0.0));
	}
	return vec4(getToColor(uv).rgb * (1.0 - .45 * ombre * cloche(progress)), 1);
}
