// Ce qui peut se cocher et ce qui part : la dernière copie d'un fichier ne se coche pas. Sans écran.
import type { BilanMenage } from '../../plateforme/contrat/BilanMenage.ts';
import type { Cible } from '../../plateforme/contrat/Cible.ts';
import type { FichierTrouve } from '../../plateforme/contrat/FichierTrouve.ts';

export const cleDeFichier = ({ fichier }: { fichier: Cible }): string => JSON.stringify(fichier);

/** Tous les fichiers cochables du bilan, sans double : un même fichier peut être un doublon et un oublié. */
export function cochables(bilan: BilanMenage): Map<string, FichierTrouve> {
	const tous = [...bilan.doublons.flatMap(({ exemplaires }) => exemplaires), ...bilan.oublies];
	return new Map(tous.filter((un) => un.utilise_par === null).map((un) => [cleDeFichier(un), un]));
}

/** Les cases qui laisseraient un groupe de doublons sans aucun exemplaire. */
export function bloquees(bilan: BilanMenage, coches: ReadonlySet<string>): Set<string> {
	const dernieres = new Set<string>();
	for (const { exemplaires } of bilan.doublons) {
		const gardes = exemplaires.filter((un) => !coches.has(cleDeFichier(un)));
		if (gardes.length === 1 && gardes[0].utilise_par === null) dernieres.add(cleDeFichier(gardes[0]));
	}
	return dernieres;
}

/** Les cases cochées qui existent encore dans le bilan : une nouvelle recherche retire celles des fichiers partis. */
export function encoreLa(bilan: BilanMenage, coches: ReadonlySet<string>): FichierTrouve[] {
	const connus = cochables(bilan);
	return [...coches].flatMap((cle) => connus.get(cle) ?? []);
}
