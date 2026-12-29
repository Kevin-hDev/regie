// Quatre octets de NV12 par point : d'abord la lumière, puis les couleurs, une moyenne de 2 × 2 points (BT.709, plage limitée).
import { couvrir, programme, type Cachee, type Carte } from './carte.ts';

const SERRER = `uniform sampler2D image; uniform int haut;
vec3 point(int x, int y) { return texelFetch(image, ivec2(x, y), 0).rgb; }
float lumiere(int x, int y) { return 16. / 255. + dot(point(x, y), vec3(.182586, .614231, .062007)); }
vec2 teinte(int x, int y) {
	vec3 m = (point(x, y) + point(x + 1, y) + point(x, y + 1) + point(x + 1, y + 1)) * .25;
	return 128. / 255. + vec2(dot(m, vec3(-.100644, -.338572, .439216)), dot(m, vec3(.439216, -.398942, -.040274)));
}
void main() {
	ivec2 q = ivec2(gl_FragCoord.xy); int x = q.x * 4;
	if (q.y < haut) couleur = vec4(lumiere(x, q.y), lumiere(x + 1, q.y), lumiere(x + 2, q.y), lumiere(x + 3, q.y));
	else { int y = (q.y - haut) * 2; couleur = vec4(teinte(x, y), teinte(x + 2, y)); }
}`;

export function serreur(gl: Carte): { serrer: (scene: Cachee, sortie: Cachee) => void; fermer: () => void } {
	const serrer = programme(gl, SERRER);
	return {
		serrer: (scene, sortie) => {
			gl.bindFramebuffer(gl.FRAMEBUFFER, sortie.cadre);
			gl.viewport(0, 0, sortie.l, sortie.h);
			gl.useProgram(serrer.p);
			gl.disable(gl.BLEND);
			gl.bindTexture(gl.TEXTURE_2D, scene.dessus);
			gl.uniform1i(serrer.u('haut'), scene.h);
			couvrir(gl, serrer, 1, false);
		},
		fermer: () => gl.deleteProgram(serrer.p),
	};
}
