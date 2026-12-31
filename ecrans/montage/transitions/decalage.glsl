// Écrit pour Régie. License: MIT
// Le rouge et le bleu partent chacun de leur côté, et se rejoignent sur l'image suivante.
vec4 transition(vec2 uv) {
	float k = pow(cloche(progress), 2.0);
	float part = smoothstep(.3, .7, progress);
	vec3 rgb = vec3(0);
	for (int c = 0; c < 3; c++) {
		float cote = float(c - 1);
		vec2 p = .5 + (uv - .5) * (1.0 - .12 * k * (1.0 + cote * .5)) + vec2(cote * .11 * k, -cote * .02 * k);
		rgb[c] = mix(ancien(p), nouveau(p), part)[c];
	}
	return vec4(rgb, 1);
}
