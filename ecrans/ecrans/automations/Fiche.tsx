// La fiche d'une automation : ce qui la fait partir, ce qu'elle envoie, et de quoi l'ouvrir là où elle se change.
import { Fragment, type ReactNode } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Etat } from '../../composants/Etat.tsx';
import { lienVideo } from '../../coquille/route.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { AutomationVue } from '../../plateforme/contrat/AutomationVue.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/automations.ts';
import { PAS_NOTE } from '../../textes/chiffres.ts';
import { fr } from '../../textes/francais.ts';
import { jour } from '../../textes/temps.ts';
import { enService, nomEtat } from './etat.ts';

const Bloc = ({ titre, children }: { titre: string; children: ReactNode }) => <section className="bloc"><h3>{fr(titre)}</h3>{children}</section>;
/** Un nombre absent n'est pas zéro. */
const note = (nombre: number | null, dire: (nombre: number) => string): string => (nombre === null ? PAS_NOTE : dire(nombre));

export function Fiche({ vue, video, quandRetiree }: { vue: AutomationVue; video: VideoVue | undefined; quandRetiree?: () => void }) {
	const { contenu, origine } = vue;
	const { compte, declencheurs, outil, abonnes_seulement: abonnes, reponses, messages, publication, lien, creee_le: creee, envoyes, clics } = contenu;
	const plateforme = usePlateforme();
	const dire = useAvis();
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const direLErreur = (cause: unknown) => dire(enErreur(cause).message, { erreur: true });
	const ouvrir = (adresse: string) => void plateforme.ouvrirLien(adresse).catch(direLErreur);
	const liens = [...new Set(messages.flatMap(({ boutons }) => boutons.map((un) => un.lien)))].filter((un) => un !== '');
	const retirer = (automation: string) => void agir({ type: 'retirer_automations', automations: [automation] }).then((fait) => { direAvecAnnuler(T.RETIREE, fait); quandRetiree?.(); }, direLErreur);
	return (
		<>
			<dl>
				<dt>{T.DETAILS.compte}</dt><dd>{compte || PAS_NOTE}</dd>
				{declencheurs.map((un, rang) => <Fragment key={rang}><dt>{un.mots.length === 0 ? T.DEPART : T.DECLENCHEURS[un.genre]}</dt><dd>{fr(T.depart(un))}</dd></Fragment>)}
				<dt>{T.DETAILS.etat}</dt><dd><Etat genre={enService(vue) ? 'fait' : 'neutre'} texte={nomEtat(vue)} /></dd>
				<dt>{T.DETAILS.outil}</dt><dd>{outil}</dd>
				<dt>{T.DETAILS.abonnes}</dt><dd>{abonnes === null ? PAS_NOTE : abonnes ? T.OUI : T.NON}</dd>
				<dt>{T.DETAILS.envoyes}</dt><dd>{note(envoyes, T.fois)}</dd>
				<dt>{T.DETAILS.clics}</dt><dd>{note(clics, T.personnes)}</dd>
				{creee && <><dt>{T.DETAILS.creee}</dt><dd>{jour(`${creee}T12:00`)}</dd></>}
				<dt>{T.DETAILS.verifiee}</dt><dd>{jour(origine.le)}</dd>
				{video && <><dt>{T.DETAILS.video}</dt><dd><a href={lienVideo(video.id)}>{fr(video.titre)}</a></dd></>}
			</dl>
			{publication !== '' && <Bloc titre={T.PUBLICATION}><p className="texte-libre">{publication}</p></Bloc>}
			{reponses.length > 0 && <Bloc titre={reponses.length === 1 ? T.REPONSES.une : T.REPONSES.plusieurs}>{reponses.map((une, rang) => <p key={rang} className="texte-libre">{une}</p>)}</Bloc>}
			{messages.map(({ texte, boutons, quand }, rang) => (
				<Bloc key={rang} titre={T.nomMessage(rang, boutons.some((un) => un.lien !== ''))}>
					{quand !== '' && <p className="discret petit">{quand}</p>}
					<p className="texte-libre">{texte}</p>
					{boutons.map((un, place) => <p key={place} className="discret petit">{fr(T.bouton(un.texte))}</p>)}
				</Bloc>
			))}
			{liens.length > 0 && <Bloc titre={T.LIEN_ENVOYE}>{liens.map((un) => <Bouton key={un} genre="lien" onClick={() => ouvrir(un)}>{un}</Bouton>)}</Bloc>}
			{lien !== '' && <Bouton genre="fort" onClick={() => ouvrir(lien)}>{T.OUVRIR_PUBLICATION}</Bouton>}
			{origine.type === 'fewchat'
				? <Bouton genre={lien === '' ? 'fort' : 'normal'} onClick={() => ouvrir(origine.page)}>{T.OUVRIR_FEWCHAT}</Bouton>
				: <Bouton enCours={enCours} onClick={() => retirer(origine.automation)}>{T.RETIRER}</Bouton>}
		</>
	);
}
