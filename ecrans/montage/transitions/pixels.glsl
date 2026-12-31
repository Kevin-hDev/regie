// Écrit pour Régie. License: MIT
// L'image devient de gros carrés, qui redeviennent nets sur la suivante.
vec4 transition(vec2 uv) {
	float cote = .11 * pow(cloche(progress), 2.0);
	vec2 p = cote > .002 ? (floor((uv - .5) / cote) + .5) * cote + .5 : uv;
	return mix(ancien(p), nouveau(p), smoothstep(.4, .6, progress));
}
