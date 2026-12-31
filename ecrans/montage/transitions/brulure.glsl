// Écrit pour Régie. License: MIT
// La pellicule brûle : le trou s'agrandit, bordé de braises, et laisse voir la suite.
vec4 transition(vec2 uv) {
	float v = fractal(uv * 4.5) * .75 + length(uv - vec2(.82, .28)) * .45;
	float seuil = mix(-.25, 1.55, progress);
	float d = v - seuil;
	vec3 image = (d < 0.0 ? getToColor(uv) : getFromColor(uv)).rgb;
	if (d >= 0.0) image = mix(image, vec3(.18, .05, 0), (1.0 - smoothstep(.02, .2, d)) * .85);
	vec3 braise = mix(vec3(1.0, .28, 0), vec3(1.0, .95, .7), 1.0 - smoothstep(0.0, .045, abs(d)));
	return vec4(mix(image, braise, 1.0 - smoothstep(.01, .085, abs(d))), 1);
}
