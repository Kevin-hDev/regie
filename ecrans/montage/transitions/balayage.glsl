// Écrit pour Régie. License: MIT
// Un trait de lumière descend et réécrit l'image ligne par ligne.
vec4 transition(vec2 uv) {
	float d = (1.0 - uv.y) - mix(-.2, 1.2, progress);
	float pres = exp(-d * d * 260.0);
	vec2 p = uv + vec2(sin(uv.y * 260.0) * .035 * pres, 0);
	vec3 image = (d < 0.0 ? nouveau(p) : ancien(p)).rgb;
	float lignes = .5 * step(.5, fract(uv.y * 120.0)) * exp(-d * d * 30.0) * smoothstep(0.0, .3, cloche(progress));
	return vec4(image * (1.0 - lignes) + vec3(.35, .9, 1.0) * exp(-d * d * 2500.0) + vec3(.1, .35, .5) * pres * .6, 1);
}
