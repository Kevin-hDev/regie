// Où et quand la vidéo sort : un réseau par ligne, ceux de son compte d'abord.
import { useEffect, useRef, useState } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Zone } from '../../../composants/Zone.tsx';
import { estAClasser, sortiesDe } from '../../../donnees/sorties.ts';
import { useLecture } from '../../../donnees/useLecture.ts';
import { useMaintenant } from '../../../donnees/useMaintenant.ts';
import { useSorties } from '../../../donnees/useSorties.ts';
import type { Releve } from '../../../plateforme/contrat/Releve.ts';
import type { Reseau } from '../../../plateforme/contrat/Reseau.ts';
import type { VideoDetail } from '../../../plateforme/contrat/VideoDetail.ts';
import { nomReseau } from '../../../textes/controle.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/sorties.ts';
import { AClasser } from '../../sorties/AClasser.tsx';
import { EnLigne } from '../../sorties/EnLigne.tsx';
import { Planifier } from '../../sorties/Planifier.tsx';
import { reseauxDe } from '../../sorties/reseaux.ts';
import { FeuilleReleve } from './FeuilleReleve.tsx';
import { SortieReseau } from './SortieReseau.tsx';
import './voletSorties.css';

/** Quelle feuille est ouverte, et pour quel réseau ; `reseau` null : plusieurs à la fois. */
type Ouverte = { quoi: 'planifier' | 'constater'; reseau: Reseau } | { quoi: 'planifier'; reseau: null } | { quoi: 'releve'; reseau: Reseau; releve: Releve | null };

export function VoletSorties({ detail }: { detail: VideoDetail }) {
	const { vue, fiche } = detail;
	const maintenant = useMaintenant();
	const { planifier, enRoute } = useSorties();
	const { donnees: demarrage, etat, reessayer } = useLecture({ type: 'demarrage' });
	const [ouverte, setOuverte] = useState<Ouverte | null>(null);
	const { compte, siens, autres } = reseauxDe(detail, demarrage?.atelier?.fiche.comptes ?? []);
	const prevue = ouverte?.reseau && fiche.sorties[ouverte.reseau]?.prevue_le;
	const aucune = vue.sorties.length === 0;
	const zone = useRef<HTMLDivElement>(null);
	/** La ligne où la personne agit : son bouton change de nom ou s'en va, et le clavier doit y rester. */
	const suivie = useRef<Reseau | null>(null);
	useEffect(() => {
		if (suivie.current === null || document.activeElement !== document.body) return;
		zone.current?.querySelector<HTMLElement>(`[data-reseau="${suivie.current}"]`)?.focus({ preventScroll: true });
		suivie.current = null;
	});
	const ouvrir = (suite: Ouverte) => { suivie.current = suite.reseau; setOuverte(suite); };
	const fermer = () => setOuverte(null);
	/** Avec les réseaux prévus au même moment : une vidéo sort souvent partout à la fois. */
	const ensemble = (reseau: Reseau) => [reseau, ...(sortiesDe([vue]).find(({ enLigne, reseaux }) => !enLigne && reseaux.includes(reseau))?.reseaux.filter((un) => un !== reseau) ?? [])];
	const lignes = (reseaux: Reseau[]) => (
		<ul>
			{reseaux.map((reseau) => (
				<SortieReseau key={reseau} reseau={reseau} compte={compte} sortie={fiche.sorties[reseau]} maintenant={maintenant} occupe={enRoute.length > 0}
					planifier={() => ouvrir({ quoi: 'planifier', reseau })} constater={() => ouvrir({ quoi: 'constater', reseau })} noter={(releve) => ouvrir({ quoi: 'releve', reseau, releve })} retirer={() => { suivie.current = reseau; void planifier(fiche.id, [reseau], null); }} />
			))}
		</ul>
	);
	return (
		<Zone etat={etat} vide={demarrage === undefined} siVide={null} reessayer={reessayer}>
			<div ref={zone} className="volet-sorties">
				{estAClasser(vue) && <AClasser video={vue} />}
				{aucune && <p className="discret">{fr(T.AIDE)}</p>}
				<Bouton genre={aucune ? 'fort' : 'normal'} onClick={() => ouvrir({ quoi: 'planifier', reseau: null })}>{T.PLANIFIER_LA_SORTIE}</Bouton>
				{siens.length > 0 && <section aria-label={fr(compte!.nom)}><h3>{fr(compte!.nom)}</h3>{lignes(siens)}</section>}
				<section aria-label={siens.length > 0 ? T.AUTRES_RESEAUX : T.LES_RESEAUX}><h3>{siens.length > 0 ? T.AUTRES_RESEAUX : T.LES_RESEAUX}</h3>{lignes(autres)}</section>
			</div>
			{ouverte?.quoi === 'planifier' && <Planifier video={vue} sortie={ouverte.reseau && prevue ? { le: prevue, reseaux: [ouverte.reseau] } : undefined} reseau={ouverte.reseau ?? undefined} quandFerme={fermer} />}
			{ouverte?.quoi === 'constater' && <EnLigne video={vue} reseaux={ensemble(ouverte.reseau)} dit={ouverte.reseau} compte={compte} quandFerme={fermer} />}
			{ouverte?.quoi === 'releve' && <FeuilleReleve video={vue} reseau={ouverte.reseau} nom={nomReseau(ouverte.reseau, compte)} releve={ouverte.releve} quandFerme={fermer} />}
		</Zone>
	);
}
