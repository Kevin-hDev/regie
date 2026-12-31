// Écrit pour Régie. License: MIT
// Un soleil dans l'objectif : il grandit jusqu'à tout couvrir, avec son trait de lumière, puis se retire.
vec4 transition(vec2 uv) {
	float k = pow(cloche(progress), 2.0);
	vec3 image = (progress < .5 ? getFromColor(uv) : getToColor(uv)).rgb;
	vec2 q = uv - vec2(mix(.3, .7, progress), .58);
	float r = length(q);
	float coeur = exp(-r * r / (.002 + .3 * k * k)) * 1.6;
	float trait = exp(-abs(q.y) * 55.0) * exp(-abs(q.x) * 1.6) * 1.2;
	float anneau = exp(-pow((r - .32) * 22.0, 2.0)) * .3;
	vec3 lumiere = vec3(1.0, .96, .85) * coeur + vec3(.6, .75, 1.0) * trait + vec3(1.0, .6, .35) * anneau;
	return vec4(1.0 - (1.0 - image) * (1.0 - clamp(lumiere * smoothstep(0.0, .5, k), 0.0, 1.0)), 1);
}
