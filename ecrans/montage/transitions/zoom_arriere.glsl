// Écrit pour Régie. License: MIT
// La caméra recule : l'ancienne image s'éloigne, la nouvelle, d'abord très près, prend sa place.
vec4 transition(vec2 uv) {
	float t = adouci(progress);
	float part = smoothstep(.3, .7, t);
	float grain = alea(uv * 917.0);
	float force = .25 * pow(cloche(progress), 2.0);
	vec4 somme = vec4(0);
	for (int i = 0; i < 16; i++) {
		vec2 p = (uv - .5) * (1.0 - force * (float(i) + grain) / 16.0);
		somme += mix(ancien(.5 + p * (1.0 + 1.6 * t)), nouveau(.5 + p / (1.0 + 1.6 * (1.0 - t))), part);
	}
	return somme / 16.0;
}
