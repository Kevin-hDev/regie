// Les instants écrits sous la règle du temps.
const PAS = [1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600, 7200];

/** Jamais plus de `combien` + 1 : la durée est celle qu'un fichier annonce, et il peut annoncer des siècles. */
export function graduations(dureeS: number, combien: number): number[] {
	const pas = PAS.find((possible) => dureeS / possible <= combien) ?? Math.ceil(dureeS / combien);
	return Array.from({ length: Math.floor(dureeS / pas) + 1 }, (_, rang) => rang * pas).filter((instant) => instant < dureeS * 0.92);
}
