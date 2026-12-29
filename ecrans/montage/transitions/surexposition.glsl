// Écrit pour Régie. License: MIT
// L'exposition monte jusqu'à brûler les clairs, puis redescend sur l'image suivante.
vec4 transition(vec2 uv) {
	float k = pow(cloche(progress), 2.0);
	float part = smoothstep(.35, .65, progress);
	vec3 image = mix(getFromColor(uv), getToColor(uv), part).rgb;
	vec3 halo = vec3(0);
	for (int i = 0; i < 32; i++) {
		float a = float(i) * 2.399963, r = .09 * sqrt((float(i) + alea(uv * 917.0)) / 32.0);
		vec2 p = uv + r * vec2(cos(a), sin(a));
		halo += max(vec3(0), mix(ancien(p), nouveau(p), part).rgb - .45);
	}
	vec3 jour = min(image * (1.0 + .6 * k) + halo / 32.0 * 1.6 * k, 1.0); return vec4(mix(jour, vec3(1.0, .98, .94), .8 * k * k + .1 * k), 1);
}
