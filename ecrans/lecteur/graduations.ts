// Les instants écrits sous la règle du temps.
const PAS = [1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600, 7200];

/** Jamais plus de `combien` + 1 : la durée est celle qu'un fichier annonce, et il peut annoncer des siècles. */
export function graduations(dureeS: number, combien: number): number[] {
	const pas = PAS.find((possible) => dureeS / possible <= combien) ?? Math.ceil(dureeS / combien);
	return Array.from({ length: Math.floor(dureeS / pas) + 1 }, (_, rang) => rang * pas).filter((instant) => instant < dureeS * 0.92);
}

const PAS_IMAGES = [1, 2, 5, 10];
/** Bien plus que ce qu'un écran porte : la durée vient d'un fichier. */
const ENTRE_MAX = 400;
/** `image` : comptée depuis sa seconde ; 0, la seconde elle-même. */
export type Graduation = { s: number; image: number };

/** Entre deux instants, à `ecartS` au moins l'une de l'autre. Sous la seconde, le pas se compte en images et chaque seconde garde la sienne. */
export function graduationsEntre(deS: number, aS: number, ecartS: number, ips: number): Graduation[] {
	const images = PAS_IMAGES.find((pas) => pas / ips >= ecartS);
	const pas = images === undefined ? (PAS.find((possible) => possible >= ecartS) ?? PAS.at(-1)!) : 1;
	const premiere = Math.max(0, Math.floor(deS / pas));
	const secondes = Array.from({ length: Math.max(0, Math.min(ENTRE_MAX, Math.floor(aS / pas) - premiere + 1)) }, (_, rang) => (premiere + rang) * pas);
	if (images === undefined) return secondes.map((s) => ({ s, image: 0 }));
	const dedans = Array.from({ length: Math.floor((ips - images) / images) + 1 }, (_, rang) => rang * images);
	return secondes.flatMap((s) => dedans.map((image) => ({ s, image }))).filter(({ s, image }) => s + image / ips >= deS && s + image / ips <= aS).slice(0, ENTRE_MAX);
}
