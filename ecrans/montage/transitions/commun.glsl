// Écrit pour Régie. License: MIT
// Ce que les transitions partagent, collé devant le code de chacune.
const float PI = 3.14159265359;

float alea(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453); }
float bruit(vec2 p) {
	vec2 i = floor(p), f = fract(p);
	f = f * f * (3.0 - 2.0 * f);
	return mix(mix(alea(i), alea(i + vec2(1, 0)), f.x), mix(alea(i + vec2(0, 1)), alea(i + vec2(1, 1)), f.x), f.y);
}
float fractal(vec2 p) { return bruit(p) * .57 + bruit(p * 2.03) * .29 + bruit(p * 4.01) * .14; }

// Départ et arrivée en douceur, sans jamais dépasser.
float adouci(float t) { return t < .5 ? 4.0 * t * t * t : 1.0 - pow(2.0 - 2.0 * t, 3.0) / 2.0; }
// 0 aux deux bouts, 1 au milieu.
float cloche(float t) { return max(0.0, sin(PI * t)); }

// Hors de l'image, elle se reflète : ni bord noir ni traînée.
vec2 miroir(vec2 p) {
	vec2 q = (p - .5) / proportions + .5;
	q = 1.0 - abs(mod(q, 2.0) - 1.0);
	return (q - .5) * proportions + .5;
}
vec4 ancien(vec2 p) { return getFromColor(miroir(p)); }
vec4 nouveau(vec2 p) { return getToColor(miroir(p)); }

// La nouvelle image apparaît là où `d` est négatif, avec un liseré blanc sur le bord.
vec4 decouper(vec2 uv, float d) {
	vec4 image = mix(getFromColor(uv), getToColor(uv), smoothstep(.003, -.003, d));
	return mix(image, vec4(1), (1.0 - smoothstep(.004, .009, abs(d))) * .9);
}
