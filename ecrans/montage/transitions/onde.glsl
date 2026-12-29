// Écrit pour Régie. License: MIT
// Des ronds dans l'eau partent du centre et mêlent les deux images.
vec4 transition(vec2 uv) {
	vec2 q = uv - .5;
	float r = length(q);
	float vague = sin(r * 55.0 - progress * 28.0);
	vec2 p = uv + q / max(r, .001) * vague * .035 * cloche(progress);
	vec4 image = mix(ancien(p), nouveau(p), smoothstep(.2, .8, progress * 1.6 - r * .85));
	return vec4(image.rgb + vague * .09 * cloche(progress), 1);
}
