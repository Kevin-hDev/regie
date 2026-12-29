// Écrit pour Régie. License: MIT
// Une page qui se tourne depuis le coin du bas, en s'enroulant.
const float R = .11;

bool dedans(vec2 p) { return p == clamp(p, 0.0, 1.0); }

vec4 transition(vec2 uv) {
	vec2 n = normalize(vec2(1.0, -.45));
	float pli = mix(n.x + .001, n.y - PI * R - .05, adouci(progress));
	float a = dot(uv, n), d = a - pli;
	if (d > R) {
		float ombre = .5 * (1.0 - smoothstep(R, R + .16, d)) * smoothstep(0.0, .15, cloche(progress));
		return vec4(getToColor(uv).rgb * (1.0 - ombre), 1);
	}
	// Le dos de la page : sur le rouleau, ou déjà rabattu à plat par-dessus.
	float arc = d > 0.0 ? R * (PI - asin(d / R)) : PI * R - d;
	vec2 dos = uv + n * (pli + arc - a);
	if (dedans(dos)) {
		float jour = d > 0.0 ? .75 + .25 * sqrt(max(0.0, 1.0 - d * d / (R * R))) : .96;
		return vec4(mix(getFromColor(dos).rgb, vec3(.95, .93, .9), .78) * jour, 1);
	}
	if (d > 0.0) {
		vec2 devant = uv + n * (pli + R * asin(d / R) - a);
		if (dedans(devant)) return vec4(getFromColor(devant).rgb * (1.0 - .25 * d / R), 1);
		return vec4(getToColor(uv).rgb * .7, 1);
	}
	return getFromColor(uv);
}
