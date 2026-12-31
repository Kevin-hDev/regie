// Écrit pour Régie. License: MIT
// L'image s'éteint dans une couleur unie, la suivante en sort.
uniform float teinte;

vec4 transition(vec2 uv) {
	vec4 image = progress < .5 ? getFromColor(uv) : getToColor(uv);
	return vec4(mix(vec3(teinte), image.rgb, smoothstep(0.0, .5, abs(progress - .5))), 1);
}
