// Ce que tout dessin sur la carte graphique partage : un programme, une texture, une image qu'on peint sans la montrer.
export type Carte = WebGL2RenderingContext;
export type Programme = { p: WebGLProgram; u: (nom: string) => WebGLUniformLocation | null };
export type Cachee = { dessus: WebGLTexture; cadre: WebGLFramebuffer; l: number; h: number };

// `sens` à -1 range l'image la tête en bas : c'est l'ordre dans lequel readPixels rend la première ligne d'abord.
const PLACER = `#version 300 es
in vec2 coin; uniform vec4 coupe; uniform mat3x2 matrice; uniform vec2 cadre; uniform float sens; out vec2 uv;
void main() {
	uv = coupe.xy + coin * coupe.zw;
	vec2 part = matrice * vec3(coin - .5, 1) / cadre;
	gl_Position = vec4(part.x * 2. - 1., (1. - part.y * 2.) * sens, 0, 1);
}`;

/** `points` : la couleur de chaque point, sans sa première ligne ni sa précision. */
export function programme(gl: Carte, points: string): Programme {
	const p = gl.createProgram();
	for (const [sorte, texte] of [[gl.VERTEX_SHADER, PLACER], [gl.FRAGMENT_SHADER, `#version 300 es\nprecision highp float; in vec2 uv; out vec4 couleur;\n${points}`]] as const) {
		const morceau = gl.createShader(sorte)!;
		gl.shaderSource(morceau, texte);
		gl.compileShader(morceau);
		gl.attachShader(p, morceau);
		gl.deleteShader(morceau);
	}
	gl.bindAttribLocation(p, 0, 'coin');
	gl.linkProgram(p);
	if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(`Dessin impossible : ${gl.getProgramInfoLog(p)}`);
	const connus = new Map<string, WebGLUniformLocation | null>();
	return { p, u: (nom) => { if (!connus.has(nom)) connus.set(nom, gl.getUniformLocation(p, nom)); return connus.get(nom)!; } };
}

/** L'image couvre tout le cadre. `renversee` : elle a été peinte ici, sa première ligne est en bas. */
export function couvrir(gl: Carte, { u }: Programme, sens: 1 | -1, renversee: boolean): void {
	gl.uniform4f(u('coupe'), 0, renversee ? 1 : 0, 1, renversee ? -1 : 1);
	gl.uniformMatrix3x2fv(u('matrice'), false, [1, 0, 0, 1, 0.5, 0.5]);
	gl.uniform2f(u('cadre'), 1, 1);
	gl.uniform1f(u('sens'), sens);
	gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
}

export function texture(gl: Carte): WebGLTexture {
	const rendue = gl.createTexture();
	gl.bindTexture(gl.TEXTURE_2D, rendue);
	for (const [cle, valeur] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, cle, valeur);
	return rendue;
}

export function cachee(gl: Carte, l: number, h: number): Cachee {
	const dessus = texture(gl);
	gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, l, h, 0, gl.RGBA, gl.UNSIGNED_BYTE, null);
	const cadre = gl.createFramebuffer();
	gl.bindFramebuffer(gl.FRAMEBUFFER, cadre);
	gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, dessus, 0);
	return { dessus, cadre, l, h };
}
export function lacher(gl: Carte, { dessus, cadre }: Cachee): void {
	gl.deleteFramebuffer(cadre);
	gl.deleteTexture(dessus);
}
