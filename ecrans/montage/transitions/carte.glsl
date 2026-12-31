// Écrit pour Régie. License: MIT
// Une carte qui se retourne : l'ancienne image d'un côté, la nouvelle au dos.
const float RECUL = 2.2;

vec4 transition(vec2 uv) {
	float angle = adouci(progress) * PI, c = cos(angle), s = sin(angle);
	float loin = .7 * cloche(progress);
	vec2 q = uv - .5;
	float x = q.x * (RECUL + loin) / (RECUL * c - q.x * s);
	float y = q.y * (RECUL + loin + x * s) / RECUL;
	vec2 p = vec2(c >= 0.0 ? x : -x, y);
	if (max(abs(p.x), abs(p.y)) > .5001) return vec4(vec3(.03 + .05 * (1.0 - uv.y)), 1);
	vec3 face = (c >= 0.0 ? getFromColor(p + .5) : getToColor(p + .5)).rgb;
	return vec4(face * (.5 + .5 * abs(c)) + .2 * pow(s, 8.0), 1);
}
