// Les questions que l'IA a laissées sans s'arrêter, chacune avec ses réponses toutes prêtes.
import { useRef, useState, type FormEvent } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { chezLesVoisines, garderClavier } from '../../composants/clavier.ts';
import { useAvis } from '../../composants/Avis.tsx';
import { Groupe } from '../../composants/Groupe.tsx';
import { lienVideo } from '../../coquille/route.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import type { Question } from '../../plateforme/contrat/Question.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/questions.ts';

const REPONSE_MAX = 1000;

function UneQuestion({ question: { id, texte, choix }, video }: { question: Question; video: VideoVue | undefined }) {
	const ligne = useRef<HTMLLIElement>(null);
	const [libre, setLibre] = useState(choix.length === 0);
	const [saisie, setSaisie] = useState('');
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	const repondre = (reponse: string) => {
		if (enCours || reponse === '' || !ligne.current) return;
		const rendre = garderClavier(ligne.current, chezLesVoisines(ligne.current, 'button'));
		agir({ type: 'repondre_question', question: id, reponse }).then((fait) => { direAvecAnnuler(T.NOTEE, fait); requestAnimationFrame(rendre); }, (cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	};
	const envoyer = (evenement: FormEvent) => { evenement.preventDefault(); repondre(saisie.trim()); };
	return (
		<li ref={ligne} aria-label={fr(texte)}>
			<div className="question">
				<b>{fr(texte)}</b>
				{video && <a className="discret petit" href={lienVideo(video.id)}>{fr(video.titre)}</a>}
			</div>
			<div className="boutons">
				{choix.map((reponse) => <Bouton key={reponse} disabled={enCours} onClick={() => repondre(reponse)}>{fr(reponse)}</Bouton>)}
				{!libre && <Bouton genre="lien" onClick={() => setLibre(true)}>{T.AUTRE_REPONSE}</Bouton>}
				<Bouton genre="lien" disabled={enCours} onClick={() => repondre(T.LAISSE_TOMBER)}>{T.LAISSE_TOMBER}</Bouton>
			</div>
			{libre && (
				<form className="reponse" onSubmit={envoyer}>
					<Champ nom={T.REPONSE} valeur={saisie} quand={setSaisie} max={REPONSE_MAX} focus={choix.length > 0} />
					<Bouton disabled={enCours || saisie.trim() === ''} onClick={() => repondre(saisie.trim())}>{T.REPONDRE}</Bouton>
				</form>
			)}
		</li>
	);
}

export function ElleDemande({ questions, videos }: { questions: Question[]; videos: VideoVue[] }) {
	const attendent = questions.filter(({ reponse }) => reponse === '');
	if (attendent.length === 0) return null;
	return (
		<Groupe nom={T.ELLE_DEMANDE} memoire="accueil-questions" resume={T.nombreQuestions(attendent.length)}>
			<ul className="dernieres a-confirmer" aria-label={T.ELLE_DEMANDE}>
				{attendent.map((question) => <UneQuestion key={question.id} question={question} video={videos.find(({ id }) => id === question.video)} />)}
			</ul>
		</Groupe>
	);
}
