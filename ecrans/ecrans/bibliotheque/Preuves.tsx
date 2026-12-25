// Ce qui montre qu'on a la licence : les fichiers gardés, et le dossier à envoyer en cas de réclamation.
import { Eye, FileArchive, Plus, X } from 'lucide-react';
import { useId, useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { chezLesVoisines, garderClavier } from '../../composants/clavier.ts';
import { Etat } from '../../composants/Etat.tsx';
import { Infobulle } from '../../composants/Infobulle.tsx';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import { PREUVES_MAX } from '../../plateforme/contrat/bornes.ts';
import type { ElementDetail } from '../../plateforme/contrat/ElementDetail.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/bibliotheque.ts';
import { fr } from '../../textes/francais.ts';
import { jour } from '../../textes/temps.ts';
import { useGeste } from './geste.ts';

/** Choisir des fichiers, puis les garder comme preuves. Le même geste sert à « À noter » et à la liste. */
export function useAjoutPreuves(element: Id) {
	const plateforme = usePlateforme();
	const dire = useAvis();
	const { agir, faire, enCours } = useGeste(element);
	/** Un seul dialogue à la fois : le second appui en ouvrirait un autre. */
	const choisit = useRef(false);
	const ajouter = async () => {
		if (choisit.current) return;
		choisit.current = true;
		try {
			const lieux = await plateforme.choisirFichiers('autre');
			if (lieux.length > 0) await faire(() => agir({ type: 'ajouter_preuves', element, lieux }), T.PREUVE_AJOUTEE(lieux.length));
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		} finally {
			choisit.current = false;
		}
	};
	return { ajouter, enCours };
}

export function Preuves({ detail: { element: { id: element, preuves }, preuves_abimees: abimees } }: { detail: ElementDetail }) {
	const id = useId();
	const plateforme = usePlateforme();
	const dire = useAvis();
	const plus = useRef<HTMLButtonElement>(null);
	const { ajouter, enCours } = useAjoutPreuves(element);
	const { agir, faire } = useGeste(element);
	const [exporte, setExporte] = useState(false);
	const signaler = (cause: unknown) => dire(enErreur(cause).message, { erreur: true });
	const retirer = async (preuve: Id, ligne: Element) => {
		const rendre = garderClavier(ligne, [...chezLesVoisines(ligne, 'button:last-of-type'), plus.current]);
		if (await faire(() => agir({ type: 'retirer_preuve', element, preuve }), T.PREUVE_RETIREE)) requestAnimationFrame(rendre);
	};
	const exporter = async () => {
		setExporte(true);
		try {
			const lieu = await plateforme.choisirDossier();
			if (lieu === null) return;
			const { nom } = await agir({ type: 'exporter_preuves', element, lieu });
			dire(T.dossierEcrit(nom, lieu), { reste: true });
		} catch (cause) {
			signaler(cause);
		} finally {
			setExporte(false);
		}
	};
	return (
		<section aria-labelledby={id}>
			<h3 id={id}>{T.PREUVES}</h3>
			{preuves.length === 0 ? <p className="discret">{fr(T.SANS_PREUVE)}</p> : (
				<ul className="pieces-jointes">
					{preuves.map(({ id: preuve, nom, ajoutee_le }) => (
						<li key={preuve}>
							<div>
								<Infobulle texte={nom} siCoupe><p className="coupe">{nom}</p></Infobulle>
								<p className="discret petit">{jour(ajoutee_le)}</p>
								{abimees.includes(preuve) && <><Etat genre="erreur" texte={T.ABIMEE} /><p className="petit">{fr(T.PREUVE_ABIMEE)}</p></>}
							</div>
							<BoutonIcone icone={Eye} nom={T.montrerPreuve(nom)} onClick={() => void plateforme.montrer({ type: 'preuve', element, preuve }).catch(signaler)} />
							<BoutonIcone icone={X} nom={T.retirerPreuve(nom)} onClick={({ currentTarget }) => void retirer(preuve, currentTarget.closest('li')!)} />
						</li>
					))}
				</ul>
			)}
			{preuves.length >= PREUVES_MAX && <p className="discret petit">{fr(T.PREUVES_PLEINES)}</p>}
			<div className="gestes">
				{preuves.length < PREUVES_MAX && <Bouton ref={plus} icone={Plus} enCours={enCours} onClick={() => void ajouter()}>{T.COMPLETER.preuve}</Bouton>}
				<Bouton icone={FileArchive} enCours={exporte} onClick={() => void exporter()}>{T.DOSSIER_PREUVE}</Bouton>
			</div>
		</section>
	);
}
