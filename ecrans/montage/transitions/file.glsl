// Écrit pour Régie. License: MIT
// Panoramique filé : les deux images défilent d'un seul élan, étirées par la vitesse.
uniform vec2 vers;

vec4 transition(vec2 uv) {
	float t = progress < .5 ? 16.0 * pow(progress, 5.0) : 1.0 - pow(2.0 - 2.0 * progress, 5.0) / 2.0;
	float traine = .45 * pow(cloche(progress), 3.0);
	vec4 somme = vec4(0);
	float grain = alea(uv * 917.0);
	for (int i = 0; i < 32; i++) {
		vec2 p = uv - vers * (t + ((float(i) + grain) / 32.0 - .5) * traine);
		// Deux images côte à côte, puis leur reflet : la traînée ne montre jamais de vide.
		float rang = -dot(p - .5, vers);
		vec2 q = 1.0 - abs(mod(p, 2.0) - 1.0);
		vec2 dans = fract(p);
		somme += rang <= .5 ? getFromColor(rang < -.5 ? q : p) : getToColor(rang > 1.5 ? q : dans);
	}
	return somme / 32.0;
}
