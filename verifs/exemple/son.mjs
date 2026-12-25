// Le son discret d'une vidéo : quelques notes pincées, calculées par FFmpeg. Aucun enregistrement, aucune musique existante.
const PAS = 0.4;
const FORCE = 0.085;
/** En demi-tons au-dessus de la tonique : une gamme de cinq notes, où tout s'accorde. */
const MELODIE = [0, 7, 12, 16, 14, 7, 9, 12, 4, 7, 12, 19, 16, 12, 9, 7];

const frequence = (tonique, demiTons) => (tonique * 2 ** (demiTons / 12)).toFixed(2);
const pince = (f, debut, force, chute) => `${force}*between(t,${debut},${debut + 3})*exp(-${chute}*(t-${debut}))*(sin(2*PI*${f}*(t-${debut}))+0.25*sin(4*PI*${f}*(t-${debut})))`;

/** Les réglages d'entrée et de filtre de FFmpeg pour `duree` secondes de musique sur cette tonique, en hertz. `plus` : de combien de décibels la monter. */
export function son(tonique, duree, plus = 0) {
	const notes = [];
	for (let i = 0; i * PAS < duree - 0.8; i++) {
		const debut = Number((i * PAS).toFixed(2));
		notes.push(pince(frequence(tonique, MELODIE[i % MELODIE.length]), debut, FORCE, 5));
		if (i % 4 === 0) notes.push(pince(frequence(tonique / 2, MELODIE[i % MELODIE.length] % 12), debut, FORCE, 1.8));
	}
	return {
		entree: ['-f', 'lavfi', '-i', `aevalsrc=exprs='${notes.join('+')}':s=44100:d=${duree}`],
		filtre: `lowpass=f=3200,aecho=0.8:0.6:90:0.22,afade=t=in:d=0.05,afade=t=out:st=${(duree - 0.9).toFixed(2)}:d=0.9${plus ? `,volume=${plus}dB,alimiter=limit=0.8:level=false` : ''}`,
	};
}
