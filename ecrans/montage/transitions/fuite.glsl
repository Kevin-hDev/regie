// Écrit pour Régie. License: MIT
// Une fuite de lumière : un halo orangé et rose traverse l'image, qui change dessous.
vec3 tache(vec2 uv, vec2 centre, vec2 etale, vec3 teinte) {
	vec2 q = (uv - centre) / etale;
	return teinte * exp(-dot(q, q));
}

vec4 transition(vec2 uv) {
	vec3 image = mix(getFromColor(uv), getToColor(uv), smoothstep(.35, .65, progress)).rgb;
	float x = mix(-.45, 1.45, progress);
	vec2 p = uv + .16 * vec2(fractal(uv * 2.5 + progress * 2.0), fractal(uv * 2.5 - progress * 2.0)) - .08;
	vec3 lumiere = tache(p, vec2(x, .62), vec2(.3, .5), vec3(1.0, .52, .08))
		+ tache(p, vec2(x - .3, .2), vec2(.28, .34), vec3(1.0, .16, .42))
		+ tache(p, vec2(x + .22, .95), vec2(.3, .35), vec3(1.0, .82, .35))
		+ tache(p, vec2(x, .5), vec2(.08, .7), vec3(.55, .45, .3));
	lumiere = clamp(lumiere * .95 * smoothstep(0.0, .35, cloche(progress)), 0.0, 1.0);
	return vec4(1.0 - (1.0 - image) * (1.0 - lumiere), 1);
}
