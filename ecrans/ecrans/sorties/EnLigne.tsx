// Dire qu'une vidéo est en ligne, avec son lien ; ou corriger ce qui a été dit.
import { useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { ChampDate } from '../../composants/ChampDate.tsx';
import { Interrupteur } from '../../composants/Interrupteur.tsx';
import { MINUTE_MS } from '../../donnees/useMaintenant.ts';
import { useSorties, type Constat } from '../../donnees/useSorties.ts';
import { LIEN_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { Compte } from '../../plateforme/contrat/Compte.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { nomReseau } from '../../textes/controle.ts';
import { ecrireMoment, lireMoment, type Moment } from '../../textes/saisieDate.ts';
import * as T from '../../textes/sorties.ts';
import { FeuilleSortie } from './FeuilleSortie.tsx';

/** Comme le moteur, à la frontière : `https://`, puis quelque chose, sans espace. */
const LIEN = /^https:\/\/[^\s\p{Cc}]+$/u;
type Ligne = { reseau: Reseau; oui: boolean; lien: string };
type Props = { video: VideoVue; reseaux: Reseau[]; /** Le seul coché au départ ; sinon, tous. */ dit?: Reseau; compte?: Compte | null; quandFerme: () => void };

export function EnLigne({ video, reseaux, dit, compte = null, quandFerme }: Props) {
	const { constater, enRoute } = useSorties();
	const enCours = enRoute.length > 0;
	const notee = (reseau: Reseau) => video.sorties.find((une) => une.reseau === reseau);
	const premiere = notee(reseaux[0]);
	const corrige = reseaux.length === 1 && Boolean(premiere?.sortie_le);
	const [ecrit, setEcrit] = useState<Moment>(() => {
		const connue = premiere?.sortie_le ?? premiere?.prevue_le;
		// Prévue plus tard, mais déjà en ligne : l'heure prévue n'est pas la bonne.
		return ecrireMoment(connue && Date.parse(connue) <= Date.now() ? connue : new Date().toISOString());
	});
	const [lignes, setLignes] = useState<Ligne[]>(() => reseaux.map((reseau) => ({ reseau, oui: dit === undefined || dit === reseau, lien: notee(reseau)?.lien ?? '' })));
	const [faux, setFaux] = useState<Partial<Moment> & { liens?: Reseau[]; aucun?: boolean }>({});
	const changer = (reseau: Reseau, suite: Partial<Ligne>) => { setLignes((avant) => avant.map((une) => (une.reseau === reseau ? { ...une, ...suite } : une))); setFaux({}); };

	const noter = async (constats: Constat[]) => {
		const notes = await constater(video.id, constats);
		if (notes.length === constats.length) return quandFerme();
		// Ce qui est passé ne repart pas.
		setLignes((avant) => avant.filter(({ reseau }) => !notes.includes(reseau)));
	};
	const envoyer = () => {
		const lu = lireMoment(ecrit, 'passe');
		const dites = lignes.filter(({ oui }) => oui).map(({ reseau, lien }) => ({ reseau, lien: lien.trim() }));
		const liens = dites.filter(({ lien }) => lien !== '' && !LIEN.test(lien)).map(({ reseau }) => reseau);
		const heure = 'le' in lu && Date.parse(lu.le) > Date.now() + MINUTE_MS ? { heure: T.FUTUR } : {};
		const erreurs = { ...('faux' in lu ? lu.faux : heure), ...(liens.length > 0 && { liens }), ...(dites.length === 0 && { aucun: true }) };
		if ('faux' in lu || Object.keys(erreurs).length > 0) return setFaux(erreurs);
		void noter(dites.map((dite) => ({ ...dite, le: lu.le })));
	};
	return (
		<FeuilleSortie titre={corrige ? T.corrigerSur(nomReseau(reseaux[0], compte)) : T.DIRE_EN_LIGNE} video={video} bouton={corrige ? T.CORRIGER : T.NOTER} enCours={enCours} envoyer={envoyer} quandFerme={quandFerme}
			geste={corrige && <Bouton className="a-gauche" enCours={enCours} onClick={() => void noter([{ reseau: reseaux[0], le: null, lien: '' }])}>{T.PAS_EN_LIGNE}</Bouton>}>
			<ChampDate nom={T.SORTIE_LE} sens="passe" valeur={ecrit} quand={(suite) => { setEcrit((avant) => ({ ...avant, ...suite })); setFaux({}); }} faux={faux} fige={enCours} />
			{lignes.map(({ reseau, oui, lien }) => {
				const nom = nomReseau(reseau, compte);
				return (
					<div key={reseau} className="reseau-dit">
						{reseaux.length > 1 && <Interrupteur nom={nom} valeur={oui} quand={(suite) => changer(reseau, { oui: suite })} />}
						{oui && <Champ nom={T.lienSur(nom)} valeur={lien} quand={(suite) => changer(reseau, { lien: suite })} max={LIEN_CARACTERES} exemple={T.LIEN_EXEMPLE} erreur={faux.liens?.includes(reseau) ? T.LIEN_FAUX : null} fige={enCours} />}
					</div>
				);
			})}
			{faux.aucun && <p className="erreur" role="alert">{T.SANS_RESEAU}</p>}
		</FeuilleSortie>
	);
}
