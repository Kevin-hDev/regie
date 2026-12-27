// Choisir quand et où une vidéo doit sortir, ou déplacer une sortie prévue.
import { Logo, NomsReseaux } from '../../composants/Logo.tsx';
import { useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { ChampDate } from '../../composants/ChampDate.tsx';
import { Interrupteur } from '../../composants/Interrupteur.tsx';
import { Zone } from '../../composants/Zone.tsx';
import type { Sortie } from '../../donnees/sorties.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import { useSorties } from '../../donnees/useSorties.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { nomReseau } from '../../textes/controle.ts';
import { fr } from '../../textes/francais.ts';
import type { Jour } from '../../textes/jours.ts';
import { ecrireHeure, ecrireJour, ecrireMoment, lireMoment, type Moment } from '../../textes/saisieDate.ts';
import * as T from '../../textes/sorties.ts';
import { FeuilleSortie } from './FeuilleSortie.tsx';
import { reseauxDe } from './reseaux.ts';

type Props = { video: VideoVue; /** Celle qu'on déplace : ses réseaux ne se choisissent plus. */ sortie?: Pick<Sortie, 'le' | 'reseaux'>; /** Le seul coché au départ. */ reseau?: Reseau; jour?: Jour; changerVideo?: () => void; quandFerme: () => void };

export function Planifier({ video, sortie, reseau: demande, jour, changerVideo, quandFerme }: Props) {
	const { planifier, enRoute } = useSorties();
	const maintenant = useMaintenant();
	const comptes = useLecture({ type: 'demarrage' }).donnees?.atelier?.fiche.comptes ?? [];
	const { donnees: detail, etat, reessayer } = useLecture({ type: 'video', video: video.id }, { actif: sortie === undefined });
	// heure null : rien n'a été tapé, l'heure habituelle du compte se propose.
	const [ecrit, setEcrit] = useState<{ jour: string; heure: string | null }>(() => (sortie ? ecrireMoment(sortie.le) : { jour: jour === undefined ? '' : ecrireJour(jour), heure: null }));
	const [faux, setFaux] = useState<Partial<Moment & { reseaux: string }>>({});
	const [choix, setChoix] = useState<Reseau[] | null>(demande === undefined ? null : [demande]);

	const { compte, siens, autres } = detail ? reseauxDe(detail, comptes) : { compte: null, siens: [], autres: [] };
	const notee = (reseau: Reseau) => video.sorties.find((une) => une.reseau === reseau);
	const enLigne = [...siens, ...autres].filter((reseau) => notee(reseau)?.sortie_le);
	const choisis = sortie?.reseaux ?? choix ?? siens.filter((reseau) => notee(reseau) === undefined);
	const basculer = (reseau: Reseau, oui: boolean) => { setChoix(oui ? [...choisis, reseau] : choisis.filter((un) => un !== reseau)); setFaux({ ...faux, reseaux: undefined }); };
	const valeur = { jour: ecrit.jour, heure: ecrit.heure ?? (compte?.heure ? ecrireHeure(compte.heure) : '') };
	const lu = lireMoment(valeur);
	const envoyer = async () => {
		const reseaux = choisis.length === 0 ? T.SANS_RESEAU : undefined;
		if ('faux' in lu || reseaux) return setFaux({ ...('faux' in lu && lu.faux), reseaux });
		if (await planifier(video.id, choisis, lu.le)) quandFerme();
	};
	const proposer = (reseaux: Reseau[]) => (
		<ul>
			{reseaux.filter((reseau) => !enLigne.includes(reseau)).map((reseau) => {
				const prevue_le = notee(reseau)?.prevue_le;
				const nom = nomReseau(reseau, compte);
				return <li key={reseau}><Interrupteur avant={<Logo de={reseau} />} nom={prevue_le ? T.dejaPrevue(nom, prevue_le, maintenant) : nom} valeur={choisis.includes(reseau)} quand={(oui) => basculer(reseau, oui)} /></li>;
			})}
		</ul>
	);
	return (
		<FeuilleSortie titre={sortie ? T.DEPLACER_LA_SORTIE : T.PLANIFIER_LA_SORTIE} video={video} autre={changerVideo && <Bouton onClick={changerVideo}>{T.CHANGER_VIDEO}</Bouton>}
			bouton={sortie ? T.DEPLACER : T.METTRE_AU_CALENDRIER} enCours={enRoute.length > 0} envoyer={() => void envoyer()} quandFerme={quandFerme}>
			<ChampDate nom={T.JOUR} valeur={valeur} quand={(suite) => { setEcrit((avant) => ({ ...avant, ...suite })); setFaux(({ reseaux }) => ({ reseaux })); }} faux={faux} fige={enRoute.length > 0} />
			{'le' in lu && Date.parse(lu.le) <= maintenant && <p className="discret petit">{fr(T.HEURE_PASSEE)}</p>}
			{sortie ? <p className="discret"><NomsReseaux reseaux={sortie.reseaux} /></p> : (
				<Zone etat={etat} vide={detail === undefined} siVide={null} reessayer={reessayer}>
					<div className="reseaux-proposes" role="group" aria-label={fr(T.SUR_QUELS_RESEAUX)}>
						<h3>{fr(compte ? compte.nom : T.SUR_QUELS_RESEAUX)}</h3>
						{siens.length > 0 && <>{proposer(siens)}<h3>{T.AUTRES_RESEAUX}</h3></>}
						{proposer(autres)}
						{enLigne.length > 0 && <p className="discret petit">{fr(T.dejaEnLigne(enLigne))}</p>}
						{faux.reseaux && <p className="erreur" role="alert">{faux.reseaux}</p>}
					</div>
				</Zone>
			)}
		</FeuilleSortie>
	);
}
