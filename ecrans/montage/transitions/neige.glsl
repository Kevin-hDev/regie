// Écrit pour Régie. License: MIT
// La neige d'une vieille télé : le signal se perd, et revient sur une autre image.
vec4 transition(vec2 uv) {
	float k = smoothstep(0.0, .4, progress) * smoothstep(1.0, .6, progress);
	float temps = floor(progress * 24.0);
	vec2 p = uv + vec2((alea(vec2(floor(uv.y * 90.0), temps)) - .5) * .08 * k, 0);
	vec3 image = (progress < .5 ? ancien(p) : nouveau(p)).rgb;
	float grain = alea(floor(uv * vec2(270, 480)) + temps * 17.0);
	float barre = .25 * smoothstep(.12, 0.0, abs(uv.y - fract(1.0 - progress * 2.3)));
	return vec4(mix(image, vec3(grain * .85 + barre), k * .92), 1);
}
