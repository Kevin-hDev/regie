// Écrit pour Régie. License: MIT
// Des taches d'encre s'étalent ; au bord, l'encre sombre, au cœur, la suite.
vec4 transition(vec2 uv) {
	float d = min(min(length(uv - vec2(.36, .62)), length(uv - vec2(.66, .36)) + .08), length(uv - vec2(.55, .9)) + .2);
	d += (fractal(uv * 6.0) - .5) * .38 + (fractal(uv * 23.0) - .5) * .07;
	float bord = d - mix(-.45, 1.4, progress);
	vec3 image = mix(getFromColor(uv), getToColor(uv), smoothstep(.006, -.006, bord + .09)).rgb;
	float noir = smoothstep(.012, -.012, bord) * smoothstep(-.17, -.07, bord);
	return vec4(mix(image, vec3(.035, .03, .09), noir), 1);
}
