// Changer la vitesse d'un son sans changer sa hauteur : on le découpe en fenêtres qui se recouvrent, et chacune est prise
// là où elle prolonge le mieux la précédente. La même méthode que l'atempo de ffmpeg, qui fabrique le fichier final : le
// navigateur ne sait le faire que pour un élément audio, qui ne se cale pas au centième sur la vidéo.
type Son = Pick<AudioBuffer, 'length' | 'numberOfChannels' | 'getChannelData'>;

const FENETRE = 2048;
const PAS = FENETRE / 2;
const JEU = PAS / 2;
const GROSSIER = 8;
// Un travail long d'un seul tenant figerait l'écran.
const TRANCHE_MS = 12;

const FORME = Float32Array.from({ length: FENETRE }, (_, i) => 0.5 - 0.5 * Math.cos((2 * Math.PI * (i + 0.5)) / FENETRE));

function enMono(voies: Float32Array[], pas: number): Float32Array {
	const mono = new Float32Array(Math.floor(voies[0].length / pas));
	for (const voie of voies) {
		for (let i = 0; i < mono.length; i += 1) { let somme = 0; for (let j = i * pas; j < (i + 1) * pas; j += 1) somme += voie[j]; mono[i] += somme; }
	}
	return mono;
}

/** Le décalage, entre min et max, où le son ressemble le plus à ce qu'il est à suite. */
function ressemblance(son: Float32Array, suite: number, vise: number, min: number, max: number, longueur: number, saut: number): number {
	let meilleur = vise;
	let mieux = -Infinity;
	for (let place = Math.max(0, min); place <= Math.min(max, son.length - longueur); place += 1) {
		let produit = 0;
		let energie = 1e-9;
		for (let i = 0; i < longueur; i += saut) { const la = son[place + i]; produit += la * (son[suite + i] ?? 0); energie += la * la; }
		const note = produit / Math.sqrt(energie);
		if (note > mieux) { mieux = note; meilleur = place; }
	}
	return meilleur;
}

/** Les voies du son joué à vitesse, à la même hauteur. */
export async function etirer(son: Son, vitesse: number): Promise<Float32Array<ArrayBuffer>[]> {
	const voies = Array.from({ length: son.numberOfChannels }, (_, rang) => son.getChannelData(rang));
	const [fin, grossier] = [enMono(voies, 1), enMono(voies, GROSSIER)];
	const sorties = voies.map(() => new Float32Array(Math.round(son.length / vitesse)));
	let suite = 0;
	let reprise = performance.now();
	for (let debut = -PAS; debut < sorties[0].length; debut += PAS) {
		const vise = Math.round((debut + PAS) * vitesse) - PAS;
		let place = vise;
		if (debut >= 0) {
			const [ici, large] = [Math.round(vise / GROSSIER), JEU / GROSSIER];
			const proche = GROSSIER * ressemblance(grossier, Math.round(suite / GROSSIER), ici, ici - large, ici + large, PAS / GROSSIER, 1);
			place = ressemblance(fin, suite, proche, proche - GROSSIER, proche + GROSSIER, PAS, 2);
		}
		for (const [rang, sortie] of sorties.entries()) {
			const voie = voies[rang];
			for (let i = Math.max(0, -debut, -place); i < FENETRE && debut + i < sortie.length && place + i < voie.length; i += 1) sortie[debut + i] += voie[place + i] * FORME[i];
		}
		suite = place + PAS;
		if (performance.now() - reprise > TRANCHE_MS) { await new Promise((suivre) => { setTimeout(suivre); }); reprise = performance.now(); }
	}
	return sorties;
}
