// La boîte à outils : les fichiers à gauche, ce qu'on en fait à droite, ce qui se fabrique en bas.
import { FolderOpen, Upload } from 'lucide-react';
import { useRef } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Message } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { useExamens } from '../../donnees/useExamens.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import { enErreur } from '../../plateforme/plateforme.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/outils.ts';
import { Fabriques } from './Fabriques.tsx';
import { Fichiers } from './Fichiers.tsx';
import { ajouterAuxOutils, useListeOutils } from './liste.ts';
import { Reglages } from './Reglages.tsx';
import './outils.css';

export function BoiteAOutils() {
	const plateforme = usePlateforme();
	const dire = useAvis();
	const examens = useExamens(useListeOutils());
	const bouton = useRef<HTMLButtonElement>(null);
	const choisir = () => plateforme.choisirFichiers('autre').then(
		(lieux) => ajouterAuxOutils(lieux.map((lieu) => ({ type: 'lieu', lieu })), dire),
		(cause: unknown) => dire(enErreur(cause).message, { erreur: true }),
	);
	const vide = examens.length === 0;
	const choix = <Bouton ref={bouton} genre={vide ? 'fort' : 'normal'} icone={FolderOpen} onClick={choisir}>{T.CHOISIR}</Bouton>;
	return (
		<Ecran titre={TITRES.outils} outils={<>{!vide && choix}<RechercheGlobale /></>} className="boite defile">
			{vide ? (
				<div className="depot-outils">
					<Message icone={Upload} texte={T.DEPOSE} action={<><p>{fr(T.ORIGINES)}</p>{choix}</>} />
				</div>
			) : (
				<div className="boite-haut">
					<Fichiers examens={examens} apresRetrait={() => requestAnimationFrame(() => (bouton.current ?? document.querySelector<HTMLButtonElement>('.depot-outils button'))?.focus())} />
					<section className="detail defile" aria-label={T.QUOI}><Reglages examens={examens} /></section>
				</div>
			)}
			<Fabriques />
		</Ecran>
	);
}
