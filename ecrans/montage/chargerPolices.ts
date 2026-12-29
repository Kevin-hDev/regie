// Les polices d'un montage, dans la fenêtre comme dans le fil d'export. Elles passent par leurs octets : la page n'a le droit de lire
// une police ni dans une adresse `blob:`, ni dans une adresse `data:`.
import type { Id } from '../plateforme/contrat/Id.ts';
import type { Montage } from '../plateforme/contrat/Montage.ts';
import { lireOctets } from '../plateforme/octets.ts';
import { POLICES, type Livree } from './polices.ts';

/** Elle écrit ce qu'une police introuvable aurait écrit. */
export const SECOURS = 'inter';
const CHINOISE = 'noto-sans-tc';
const CARACTERE_CHINOIS = /\p{Script=Han}/u;

/** Au plus les livrées et celles de l'atelier, que le moteur borne. */
const demandees = new Map<Id, Promise<void>>();
const pretes = new Set<Id>();
const faces = new Map<Id, FontFace[]>();
// Un fil n'a pas de document : ses polices sont à lui.
const polices = (): FontFaceSet => globalThis.document?.fonts ?? (globalThis as unknown as { fonts: FontFaceSet }).fonts;

/** La police s'emploie ensuite sous le nom de sa clé. `adresse` : celle d'une police de l'utilisateur.
 * Ne rejette jamais : une police qui manque est remplacée, `policesManquantes` la nomme, et la demander à nouveau la recharge. */
export function chargerPolice(cle: Id, adresse?: string): Promise<void> {
	const deja = demandees.get(cle);
	if (deja !== undefined) return deja;
	// Retirée pendant son chargement, elle n'entre plus.
	const demande: Promise<void> = ouvrir(cle, adresse).then((lues) => {
		if (demandees.get(cle) !== demande) return;
		for (const face of lues) polices().add(face);
		faces.set(cle, lues);
		pretes.add(cle);
	}, () => { if (demandees.get(cle) === demande) demandees.delete(cle); });
	demandees.set(cle, demande);
	return demande;
}

/** Celles de l'utilisateur qui ne sont plus dans `gardees` ne se dessinent plus. */
export function oublierPolices(gardees: Record<Id, string>): void {
	for (const cle of demandees.keys()) {
		if (Object.hasOwn(gardees, cle) || POLICES.some((une) => une.cle === cle)) continue;
		demandees.delete(cle);
		pretes.delete(cle);
		for (const face of faces.get(cle) ?? []) polices().delete(face);
		faces.delete(cle);
	}
}

async function ouvrir(cle: Id, adresse: string | undefined): Promise<FontFace[]> {
	const face = async (lieu: string, graisse?: string) => new FontFace(cle, await lireOctets(lieu), graisse === undefined ? undefined : { weight: graisse }).load();
	if (adresse !== undefined) return [await face(adresse)];
	const livree = POLICES.find((une) => une.cle === cle);
	if (livree === undefined) throw new Error(`Police sans adresse : ${cle}`);
	return Promise.all(fichiers(livree).map(([nom, graisse]) => face(`/polices/${nom}.woff2`, graisse)));
}

const fichiers = ({ cle, min, max, gras }: Livree): [string, string][] => (gras ? [[cle, `${min}`], [`${cle}-gras`, `${max}`]] : [[cle, `${min} ${max}`]]);

export const chargerPolicesDe = async (montage: Montage, adresses: Record<Id, string> = {}): Promise<void> => {
	await Promise.all(policesDe(montage).map((cle) => chargerPolice(cle, adresses[cle])));
};

/** Celles que ce montage demande et qu'on n'a pas, une fois leur chargement fini. */
export const policesManquantes = (montage: Montage): Id[] => policesDe(montage).filter((cle) => !pretes.has(cle));

function policesDe({ dessus, sous_titres }: Montage): Id[] {
	const textes = dessus.flatMap(({ contenu }) => (contenu.sorte === 'texte' ? [contenu] : []));
	const mots = sous_titres.medias.flatMap(({ phrases }) => phrases.flatMap((phrase) => phrase.mots));
	if (textes.length + mots.length === 0) return [];
	const voulues = new Set([SECOURS, ...textes.map(({ style }) => style.police)]);
	if (mots.length > 0) voulues.add(sous_titres.style.police);
	if ([...textes, ...mots].some(({ texte }) => CARACTERE_CHINOIS.test(texte))) voulues.add(CHINOISE);
	return [...voulues];
}

/** Dans l'ordre où chercher un caractère, comme les écrit CSS. Seulement les prêtes : une police arrivée depuis change la liste, donc l'image. */
export const familles = (cle: Id): string => [...[cle, SECOURS, CHINOISE].filter((une) => pretes.has(une)).map((une) => `"${une}"`), 'sans-serif'].join(', ');
