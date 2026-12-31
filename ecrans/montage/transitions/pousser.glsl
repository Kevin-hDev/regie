// Écrit pour Régie. License: MIT
// La nouvelle image pousse l'ancienne, avec un départ et un freinage doux.
uniform vec2 vers;

vec4 transition(vec2 uv) {
	vec2 p = uv - vers * adouci(progress);
	return p == clamp(p, 0.0, 1.0) ? getFromColor(p) : getToColor(fract(p));
}
