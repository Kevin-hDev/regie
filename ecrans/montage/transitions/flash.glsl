// Écrit pour Régie. License: MIT
// Un éclair blanc : il monte d'un coup, l'image change dessous, il retombe.
vec4 transition(vec2 uv) {
	float blanc = progress < .3 ? pow(progress / .3, 3.0) : pow(max(0.0, 1.0 - (progress - .3) / .7), 2.0);
	vec4 image = progress < .3 ? getFromColor(uv) : nouveau(.5 + (uv - .5) * (1.0 - .08 * blanc));
	return vec4(mix(image.rgb, vec3(1), blanc), 1);
}
