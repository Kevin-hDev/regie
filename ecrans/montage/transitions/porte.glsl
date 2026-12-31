// Écrit pour Régie. License: MIT
// Deux battants s'ouvrent, la nouvelle image s'avance depuis le fond.
const float RECUL = 2.0;

vec4 transition(vec2 uv) {
	float t = adouci(progress), angle = t * 1.65, c = cos(angle), s = sin(angle);
	vec2 q = uv - .5;
	// Les deux battants sont le reflet l'un de l'autre : on calcule celui de gauche.
	float x = -abs(q.x), gond = -.5 - .5 * t;
	float long_ = RECUL * (x - gond) / (RECUL * c - x * s);
	float y = q.y * (RECUL + long_ * s) / RECUL;
	if (long_ >= 0.0 && long_ <= .5 && abs(y) <= .5001) {
		float u = -.5 + long_;
		vec2 p = vec2(q.x <= 0.0 ? u : -u, y) + .5;
		return vec4(getFromColor(p).rgb * (1.0 - .6 * s * (1.0 - long_)), 1);
	}
	vec2 p = q / mix(.55, 1.0, t) + .5;
	if (p != clamp(p, 0.0, 1.0)) return vec4(0, 0, 0, 1);
	return vec4(getToColor(p).rgb * mix(.35, 1.0, t), 1);
}
