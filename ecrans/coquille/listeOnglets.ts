// La liste des onglets, sans la fenêtre : ouvrir, fermer, avancer et reculer dans l'un d'eux, retenir et relire le tout.
export type Onglet = { id: string; adresse: string; dossier: string | null };
type Suivi = Onglet & { avant: readonly string[]; apres: readonly string[] };
export type Etat = { onglets: readonly Suivi[]; choisi: string };

export const ACCUEIL = '#/accueil';
export const ONGLETS_MAX = 20;
/** Les pages que chaque onglet retient derrière lui. */
export const PASSE_MAX = 50;
/** Une adresse retenue plus longue n'est pas de Régie. */
export const LONGUEUR_MAX = 2000;
const VERSION = 1;

// Jamais repris : un onglet fermé ne laisse pas sa place, ni ce qu'il a noté, à un autre.
let dernier = 0;
const neuf = (adresse: string, dossier: string | null): Suivi => ({ id: String(++dernier), adresse, dossier, avant: [], apres: [] });

export const choisiDe = ({ onglets, choisi }: Etat): Suivi => onglets.find(({ id }) => id === choisi)!;
const changer = (etat: Etat, suite: Partial<Suivi>): Etat => ({ ...etat, onglets: etat.onglets.map((un) => (un.id === etat.choisi ? { ...un, ...suite } : un)) });

/** null : la liste est pleine. */
export function ouvrir(etat: Etat, adresse: string, dossier: string | null, choisir: boolean): Etat | null {
	if (etat.onglets.length >= ONGLETS_MAX) return null;
	const nouveau = neuf(adresse, dossier);
	return { onglets: [...etat.onglets, nouveau], choisi: choisir ? nouveau.id : etat.choisi };
}

/** null : c'était le dernier. */
export function fermer(etat: Etat, id: string): Etat | null {
	if (etat.onglets.length === 1) return null;
	const rang = etat.onglets.findIndex((un) => un.id === id);
	const onglets = etat.onglets.filter((un) => un.id !== id);
	return { onglets, choisi: etat.choisi === id ? (onglets[rang] ?? onglets[rang - 1]).id : etat.choisi };
}

/** Une page nouvelle dans l'onglet choisi. */
export function naviguer(etat: Etat, adresse: string): Etat {
	const { adresse: quittee, avant } = choisiDe(etat);
	return changer(etat, { adresse, avant: [...avant, quittee].slice(-PASSE_MAX), apres: [] });
}

/** La même page, un réglage noté dans son adresse. */
export const deplacer = (etat: Etat, adresse: string): Etat => (choisiDe(etat).adresse === adresse ? etat : changer(etat, { adresse }));

export const avecDossier = (etat: Etat, dossier: string | null): Etat => changer(etat, { dossier });

/** null : rien avant dans cet onglet. */
export function reculer(etat: Etat): Etat | null {
	const { adresse, avant, apres } = choisiDe(etat);
	return avant.length === 0 ? null : changer(etat, { adresse: avant.at(-1)!, avant: avant.slice(0, -1), apres: [adresse, ...apres] });
}

/** null : rien après dans cet onglet. */
export function avancer(etat: Etat): Etat | null {
	const { adresse, avant, apres } = choisiDe(etat);
	return apres.length === 0 ? null : changer(etat, { adresse: apres[0], avant: [...avant, adresse], apres: apres.slice(1) });
}

/** `rang` : sa place dans la rangée une fois déplacé. */
export function ranger(etat: Etat, id: string, rang: number): Etat {
	const onglet = etat.onglets.find((un) => un.id === id);
	if (onglet === undefined) return etat;
	const autres = etat.onglets.filter((un) => un !== onglet);
	const place = Math.max(0, rang);
	return { ...etat, onglets: [...autres.slice(0, place), onglet, ...autres.slice(place)] };
}

export function voisinDe({ onglets, choisi }: Etat, sens: 1 | -1): string {
	return onglets.at((onglets.findIndex(({ id }) => id === choisi) + sens) % onglets.length)!.id;
}

export const aRetenir = ({ onglets, choisi }: Etat) => ({ version: VERSION, onglets: onglets.map(({ adresse, dossier }) => ({ adresse, dossier })), choisi: onglets.findIndex(({ id }) => id === choisi) });

const estAdresse = (lue: unknown): lue is string => typeof lue === 'string' && lue.startsWith('#/') && lue.length <= LONGUEUR_MAX;

/** `presente` : l'adresse déjà ouverte au chargement, vide sinon. `ancien` : le dossier choisi avant que les onglets existent. */
export function relire({ version, onglets, choisi }: Record<string, unknown>, presente: string, ancien: string | null): Etat {
	const lus = (version === VERSION && Array.isArray(onglets) ? (onglets as unknown[]) : []).slice(0, ONGLETS_MAX).flatMap((lu, rang) => {
		const { adresse, dossier } = (lu ?? {}) as Record<string, unknown>;
		return estAdresse(adresse) ? [{ rang, onglet: neuf(adresse, typeof dossier === 'string' ? dossier : null) }] : [];
	});
	if (lus.length === 0) lus.push({ rang: 0, onglet: neuf(ACCUEIL, ancien) });
	const etat: Etat = { onglets: lus.map(({ onglet }) => onglet), choisi: (lus.find(({ rang }) => rang === choisi) ?? lus[0]).onglet.id };
	return estAdresse(presente) ? deplacer(etat, presente) : etat;
}
