// Écrit pour Régie. License: MIT
// L'image s'enroule sur elle-même, et la suivante se déroule.
vec4 transition(vec2 uv) {
	vec2 q = uv - .5;
	float pres = max(0.0, 1.0 - length(q) / .75);
	float angle = (progress < .5 ? 1.0 : -1.0) * 9.0 * pow(cloche(progress), 2.0) * pres * pres;
	vec2 p = mat2(cos(angle), -sin(angle), sin(angle), cos(angle)) * q + .5;
	return mix(ancien(p), nouveau(p), smoothstep(.35, .65, progress));
}
