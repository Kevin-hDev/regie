// Écrit pour Régie. License: MIT
// La caméra fonce dans l'image : tout s'étire depuis le centre, et l'on arrive sur la suivante.
vec4 transition(vec2 uv) {
	float force = .55 * pow(cloche(progress), 2.0);
	float part = smoothstep(.35, .65, progress);
	float grain = alea(uv * 917.0);
	float avance = 1.0 - .45 * adouci(clamp(progress * 2.0, 0.0, 1.0));
	float arrivee = 1.0 + .45 * (1.0 - adouci(clamp(progress * 2.0 - 1.0, 0.0, 1.0)));
	vec4 somme = vec4(0);
	for (int i = 0; i < 24; i++) {
		float k = 1.0 - force * (float(i) + grain) / 24.0;
		somme += mix(ancien(.5 + (uv - .5) * k * avance), nouveau(.5 + (uv - .5) * k * arrivee), part);
	}
	return somme / 24.0 * (1.0 + .15 * cloche(progress));
}
