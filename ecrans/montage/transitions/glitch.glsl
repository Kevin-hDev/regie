// Écrit pour Régie. License: MIT
// L'image casse en bandes décalées, les couleurs se séparent, la suivante arrive par morceaux.
vec4 transition(vec2 uv) {
	float k = cloche(progress);
	float temps = floor(progress * 14.0);
	float bande = floor((uv.y + alea(vec2(temps, 3)) * .2) * 14.0);
	float coup = alea(vec2(bande, temps));
	float decale = step(.45, coup) * (alea(vec2(temps, bande)) - .5) * .35 * k;
	float bloc = alea(vec2(floor(uv.x * 4.0) + bande * 7.0, temps + 11.0));
	bool suivant = bloc < smoothstep(.25, .75, progress);
	vec2 p = uv + vec2(decale, 0);
	vec2 ecart = vec2(.045 * k * (.4 + coup), 0);
	vec3 rgb = suivant
		? vec3(nouveau(p + ecart).r, nouveau(p).g, nouveau(p - ecart).b)
		: vec3(ancien(p + ecart).r, ancien(p).g, ancien(p - ecart).b);
	rgb *= 1.0 - .25 * k * step(.5, fract(uv.y * 160.0));
	return vec4(rgb + step(.93, coup) * k * .25, 1);
}
