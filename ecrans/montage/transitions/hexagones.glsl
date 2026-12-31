// Écrit pour Régie. License: MIT
// Des alvéoles s'allument du centre vers les bords.
vec4 transition(vec2 uv) {
	vec2 p = (uv - .5) * 9.0;
	const vec2 pas = vec2(1.0, 1.7320508);
	vec2 a = mod(p, pas) - pas * .5, b = mod(p - pas * .5, pas) - pas * .5;
	vec2 ici = dot(a, a) < dot(b, b) ? a : b;
	vec2 centre = (p - ici) / 9.0;
	float k = clamp((progress - length(centre) * .8 - alea(floor(centre * 31.0)) * .1) / .3, 0.0, 1.0);
	float bord = max(abs(ici.x), dot(abs(ici), vec2(.5, .8660254))) - k * .52;
	vec4 image = mix(getFromColor(uv), getToColor(uv), k > 0.0 ? smoothstep(.02, -.02, bord) : 0.0);
	return mix(image, vec4(1), (1.0 - smoothstep(0.0, .04, abs(bord))) * cloche(k) * .8);
}
