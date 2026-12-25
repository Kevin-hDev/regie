// La licence telle qu'elle s'écrit dans sa fenêtre, et ce qui en part.
import type { Licence } from '../../plateforme/contrat/Licence.ts';
import type { LicenceNotee } from '../../plateforme/contrat/LicenceNotee.ts';
import { LICENCES } from '../../plateforme/contrat/licences.ts';
import type { VersionCc } from '../../plateforme/contrat/VersionCc.ts';
import { FIN_FAUSSE, PRECISION_VIDE } from '../../textes/bibliotheque.ts';

export type Saisie = { licence: Licence | null; version: VersionCc; precision: string; fin: string };
export type Erreurs = { precision?: string; fin?: string };

/** Celle que Régie a lue. */
export const VERSION_LUE: VersionCc = '4.0';
export const aVersion = (licence: Licence): boolean => licence.startsWith('cc_by');
/** Le jour où Régie a lu le texte de cette licence ; null si elle ne l'a pas lu, ou pas dans cette version. */
export const lueLe = (licence: Licence, version: VersionCc): string | null => (aVersion(licence) && version !== VERSION_LUE ? null : (LICENCES.find((connue) => connue.licence === licence)?.lu_le ?? null));
export const exigePrecision = (licence: Licence): boolean => licence === 'autre';
export const aPrecision = (licence: Licence): boolean => ['achat', 'abonnement', 'accord_ecrit', 'autre'].includes(licence);
export const aFin = (licence: Licence): boolean => licence === 'achat' || licence === 'abonnement';

/** « 06/01/2027 » devient « 2027-01-06 » ; null si ce jour n'existe pas. */
export function lireDate(texte: string): string | null {
	const lu = /^(\d{1,2})\/(\d{1,2})\/([1-9]\d{3})$/.exec(texte.trim());
	if (lu === null) return null;
	const [jour, mois, annee] = lu.slice(1).map(Number);
	const date = new Date(Date.UTC(annee, mois - 1, jour));
	return date.getUTCDate() === jour && date.getUTCMonth() === mois - 1 ? date.toISOString().slice(0, 10) : null;
}
export const ecrireDate = (date: string): string => date.split('-').reverse().join('/');

export const saisieDe = (notee: LicenceNotee | null): Saisie => ({ licence: notee?.licence ?? null, version: notee?.version_cc ?? VERSION_LUE, precision: notee?.precision ?? '', fin: notee?.fin ? ecrireDate(notee.fin) : '' });

/** Ce qui part à Régie, ou ce qui ne va pas, champ par champ. Un champ que la licence choisie ne montre pas n'est ni contrôlé ni envoyé. */
export function noterLicence({ licence, version, precision, fin }: Saisie): { licence: LicenceNotee | null } | Erreurs {
	if (licence === null) return { licence: null };
	const precise = aPrecision(licence) ? precision.trim() : '';
	const ecrite = aFin(licence) ? fin.trim() : '';
	const lue = ecrite === '' ? null : lireDate(ecrite);
	const erreurs: Erreurs = {
		...(exigePrecision(licence) && precise === '' ? { precision: PRECISION_VIDE } : {}),
		...(ecrite !== '' && lue === null ? { fin: FIN_FAUSSE } : {}),
	};
	if (Object.keys(erreurs).length > 0) return erreurs;
	return { licence: { licence, version_cc: aVersion(licence) ? version : VERSION_LUE, precision: precise, fin: lue } };
}
