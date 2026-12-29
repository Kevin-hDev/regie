// Écrit pour Régie. License: MIT
// Un déclencheur : les lames se ferment, puis s'ouvrent sur un coup de flash.
vec4 transition(vec2 uv) {
	vec2 q = uv - .5;
	float a = mod(atan(q.y, q.x) - progress * 1.6, PI / 3.0) - PI / 6.0;
	float ouverture = .9 * pow(abs(2.0 * progress - 1.0), 1.6);
	float dedans = length(q) * cos(a) - ouverture;
	vec4 image = progress < .5 ? getFromColor(uv) : getToColor(uv);
	float eclair = progress < .5 ? 0.0 : pow(max(0.0, 1.0 - (progress - .5) * 2.0), 2.0) * smoothstep(.5, .6, progress);
	vec3 rendu = mix(image.rgb, vec3(1), eclair);
	float lame = smoothstep(-.003, .003, dedans);
	vec3 metal = vec3(.035 + .05 * smoothstep(PI / 6.0, -PI / 6.0, a));
	return vec4(mix(rendu, metal + .25 * (1.0 - smoothstep(0.0, .006, abs(dedans))), lame), 1);
}
