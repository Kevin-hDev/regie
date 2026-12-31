// Le menu d'un plan, d'un son, ou de tout ce qui est choisi : ce qu'on peut en faire là où est le trait. Ce qui ne servirait à rien n'y est pas.
import { MenuContextuel, type Point } from '../../../composants/MenuContextuel.tsx';
import type { Entree } from '../../../composants/CoucheMenu.tsx';
import { mediaDe } from '../../../montage/temps.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { COPIER } from '../../../textes/composants.ts';
import { INTROUVABLE, RETROUVER } from '../../../textes/montage.ts';
import { COUPER, DUPLIQUER, SUPPRIMER } from '../../../textes/musique.ts';
import { DETACHER, EMPORTER } from '../../../textes/pistesMontage.ts';
import { elementsChoisis } from '../../../textes/reglagesMontage.ts';
import { TRANSITION } from '../../../textes/transitions.ts';
import { introuvable } from '../introuvable.ts';
import { detacher } from '../menuPlan.ts';
import { mediaDeCible, mettreDessus, nomDeCible } from '../dessus/poserDessus.ts';
import { METTRE_DESSUS } from '../../../textes/montageDessus.ts';
import type { EtatMontage } from '../useMontage.ts';
import { couperGroupe, couperIci, sousLeTrait, type Cible } from './gestes.ts';
import { copier } from './gestesGroupe.ts';
import type { Gestes } from './useGestesMontage.ts';

/** « Détacher » reste proposé à un plan dont la vitesse l'empêche : le geste dit alors pourquoi. */
const peutSeDire = (voulu: ReturnType<typeof detacher>) => voulu !== 'sans_son' && voulu !== 'deja_muet';

type Props = { montage: EtatMontage; cible: Cible; point: Point; /** Le trait de lecture. */ t: number; gestes: Gestes; retrouver: (media: Id) => void; fermer: () => void };
export function MenuPiste({ montage: montageEcran, cible, point, t, gestes, retrouver, fermer }: Props) {
	const { vu: { montage, medias } } = montageEcran;
	const { id } = cible;
	const { choisis } = montageEcran;
	if (choisis.size > 1) {
		const titre = elementsChoisis(choisis.size);
		// Un sous-titre suit la voix : il se retire, et rien d'autre.
		const seCopient = typeof copier(montage, choisis) !== 'string';
		const entrees: (Entree | false)[] = [
			typeof couperGroupe(montage, choisis, t) !== 'string' && { cle: 'couper', texte: COUPER, faire: gestes.couper },
			seCopient && { cle: 'dupliquer', texte: DUPLIQUER, faire: () => gestes.dupliquer() },
			seCopient && { cle: 'copier', texte: COPIER, faire: gestes.copier },
			seCopient && { cle: 'emporter', texte: EMPORTER, faire: gestes.emporter },
			{ cle: 'supprimer', texte: SUPPRIMER, faire: () => gestes.supprimer() },
		];
		return <MenuContextuel nom={titre} point={point} fermer={fermer} sections={[{ titre, entrees: entrees.filter((entree) => entree !== false) }]} />;
	}
	if (cible.genre === 'transition') return <MenuContextuel nom={TRANSITION} point={point} fermer={fermer} sections={[{ titre: TRANSITION, entrees: [{ cle: 'supprimer', texte: SUPPRIMER, faire: () => gestes.supprimer(id) }] }]} />;
	const media = mediaDe(montage, mediaDeCible(cible) ?? '');
	const nom = nomDeCible(cible) ?? media?.nom ?? INTROUVABLE;
	const seCoupe = sousLeTrait(montage, id, t)?.id === id && typeof couperIci(montage, id, t) !== 'string';
	const entrees: (Entree | false)[] = [
		seCoupe && { cle: 'couper', texte: COUPER, faire: gestes.couper },
		cible.genre !== 'sous-titre' && { cle: 'dupliquer', texte: DUPLIQUER, faire: () => gestes.dupliquer(id) },
		cible.genre === 'plan' && peutSeDire(detacher(montage, id)) && { cle: 'detacher', texte: DETACHER, faire: () => gestes.detacher(id) },
		cible.genre === 'plan' && { cle: 'dessus', texte: METTRE_DESSUS, faire: () => mettreDessus(montageEcran, cible, t) },
		media?.origine.type === 'fichier' && introuvable(medias[media.id]) && { cle: 'retrouver', texte: RETROUVER, faire: () => retrouver(media.id) },
		{ cle: 'supprimer', texte: SUPPRIMER, faire: () => gestes.supprimer(id) },
	];
	return <MenuContextuel nom={nom} point={point} fermer={fermer} sections={[{ titre: nom, entrees: entrees.filter((entree) => entree !== false) }]} />;
}
