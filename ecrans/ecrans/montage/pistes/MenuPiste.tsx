// Le menu d'un plan ou d'un son : ce qu'on peut en faire là où est le trait. Ce qui ne servirait à rien n'y est pas.
import { MenuContextuel, type Point } from '../../../composants/MenuContextuel.tsx';
import type { Entree } from '../../../composants/CoucheMenu.tsx';
import { mediaDe } from '../../../montage/temps.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { INTROUVABLE, RETROUVER } from '../../../textes/montage.ts';
import { COUPER, DUPLIQUER, SUPPRIMER } from '../../../textes/musique.ts';
import { DETACHER } from '../../../textes/pistesMontage.ts';
import { introuvable } from '../introuvable.ts';
import { detacher } from '../menuPlan.ts';
import type { EtatMontage } from '../useMontage.ts';
import { couperIci, sousLeTrait, type Cible } from './gestes.ts';
import type { Gestes } from './useGestesMontage.ts';

type Props = { montage: EtatMontage; cible: Cible; point: Point; /** Le trait de lecture. */ t: number; gestes: Gestes; retrouver: (media: Id) => void; fermer: () => void };
export function MenuPiste({ montage: { vu: { montage, medias } }, cible, point, t, gestes, retrouver, fermer }: Props) {
	const { id } = cible;
	const media = mediaDe(montage, cible.genre === 'plan' ? cible.plan.media : cible.son.morceau);
	const nom = media?.nom ?? INTROUVABLE;
	const seCoupe = sousLeTrait(montage, id, t)?.id === id && typeof couperIci(montage, id, t) !== 'string';
	const entrees: (Entree | false)[] = [
		seCoupe && { cle: 'couper', texte: COUPER, faire: gestes.couper },
		{ cle: 'dupliquer', texte: DUPLIQUER, faire: () => gestes.dupliquer(id) },
		cible.genre === 'plan' && typeof detacher(montage, id) !== 'string' && { cle: 'detacher', texte: DETACHER, faire: () => gestes.detacher(id) },
		media?.origine.type === 'fichier' && introuvable(medias[media.id]) && { cle: 'retrouver', texte: RETROUVER, faire: () => retrouver(media.id) },
		{ cle: 'supprimer', texte: SUPPRIMER, faire: () => gestes.supprimer(id) },
	];
	return <MenuContextuel nom={nom} point={point} fermer={fermer} sections={[{ titre: nom, entrees: entrees.filter((entree) => entree !== false) }]} />;
}
