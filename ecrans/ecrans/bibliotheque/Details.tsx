// Les lignes « libellé, valeur » de la fiche. Chaque valeur qui se change s'ouvre là où elle se lit.
import { ChevronDown, Info } from 'lucide-react';
import { useAvis } from '../../composants/Avis.tsx';
import { Infobulle } from '../../composants/Infobulle.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { ContentId } from '../../plateforme/contrat/ContentId.ts';
import type { ElementDetail } from '../../plateforme/contrat/ElementDetail.ts';
import { LICENCES } from '../../plateforme/contrat/licences.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/bibliotheque.ts';
import { fr } from '../../textes/francais.ts';
import { duree, jour } from '../../textes/temps.ts';
import { ChampSurPlace } from './ChampSurPlace.tsx';
import { FenetreLicence } from './FenetreLicence.tsx';
import { nomLicence } from './filtres.ts';
import { useGeste } from './geste.ts';
import { aVersion } from './licence.ts';

/** « exemple.fr » : ce qu'on reconnaît d'un lien. */
const domaine = (lien: string): string => /^https?:\/\/(?:www\.)?([^/?#]+)/.exec(lien)?.[1] ?? lien;

type Props = { detail: ElementDetail; /** Lues dans l'image chargée. */ taille: string | null; ouvert: string | null; ouvrir: (quoi: 'licence' | 'lien', ouvert: boolean) => void };

export function Details({ detail: { vu, element }, taille, ouvert, ouvrir }: Props) {
	const plateforme = usePlateforme();
	const dire = useAvis();
	const contentId = useGeste(element.id);
	const rayon = useGeste(element.id);
	const { licence } = element;
	const luLe = LICENCES.find((connue) => connue.licence === licence?.licence)?.lu_le;
	const nom = licence === null ? T.NON_NOTEE : `${nomLicence(licence.licence)}${aVersion(licence.licence) ? `\u00a0${licence.version_cc}` : ''}`;
	const son = element.rayon !== 'image';
	const ouvrirSource = () => void plateforme.ouvrirLien(element.lien).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	return (
		<>
			<dl className="fiche-lue">
				{son && vu.mesures && <><dt>{fr(T.DETAILS.duree)}</dt><dd>{duree(vu.mesures.duree_s)}</dd></>}
				{taille && <><dt>{T.DETAILS.dimensions}</dt><dd>{taille}</dd></>}
				{son && (
					<>
						<dt className="avec-aide">{T.DETAILS.contentId}<Infobulle texte={T.AIDE_CONTENT_ID}><span role="img" tabIndex={0} aria-label={fr(T.AIDE_CONTENT_ID)}><Info className="icone petite" aria-hidden /></span></Infobulle></dt>
						<dd><Menu nom={T.DETAILS.contentId} texte={T.CONTENT_ID[element.content_id]} sections={[{ unSeul: true, entrees: (Object.keys(T.CONTENT_ID) as ContentId[]).map((cle) => ({ cle, texte: T.CONTENT_ID[cle], coche: cle === element.content_id, faire: () => { if (cle !== element.content_id) void contentId.modifier({ type: 'content_id', content_id: cle }); } })) }]} /></dd>
					</>
				)}
				<dt>{T.DETAILS.licence}</dt>
				<dd>
					<button type="button" className="bouton-menu" aria-haspopup="dialog" aria-label={fr(`${T.DETAILS.licence} : ${nom}`)} onClick={() => ouvrir('licence', true)}>
						<span>{fr(nom)}</span><ChevronDown className="icone petite" aria-hidden />
					</button>
				</dd>
				{licence?.precision && <dd className="precision discret">{fr(licence.precision)}</dd>}
				{luLe && <><dt>{fr(T.DETAILS.luLe)}</dt><dd>{T.leJour(luLe)}</dd></>}
				{licence?.fin && <><dt>{fr(T.DETAILS.fin)}</dt><dd>{T.leJour(licence.fin)}</dd></>}
				<dt>{T.DETAILS.source}</dt>
				<dd>
					<ChampSurPlace element={element.id} champ="lien" valeur={element.lien} ouvert={ouvert === 'lien'} quand={(oui) => ouvrir('lien', oui)}>
						{element.lien === '' ? <span className="discret">{fr(T.NON_NOTEE)}</span> : <button type="button" className="lien-externe coupe" onClick={ouvrirSource}>{domaine(element.lien)}</button>}
					</ChampSurPlace>
				</dd>
				{son && (
					<>
						<dt>{T.DETAILS.rayon}</dt>
						<dd><Menu nom={T.DETAILS.rayon} texte={T.RAYONS[element.rayon].titre} sections={[{ unSeul: true, entrees: (['musique', 'bruitage'] as const).map((cle) => ({ cle, texte: T.RAYONS[cle].titre, coche: cle === element.rayon, faire: () => { if (cle !== element.rayon) void rayon.modifier({ type: 'rayon', rayon: cle }); } })) }]} /></dd>
					</>
				)}
				<dt>{fr(T.DETAILS.ajoute)}</dt><dd>{jour(element.cree_le)}</dd>
			</dl>
			{ouvert === 'licence' && <FenetreLicence element={element} quandFerme={() => ouvrir('licence', false)} />}
		</>
	);
}
