import { useState } from 'react';
import { useAvis } from '../composants/Avis.tsx';
import { Bouton } from '../composants/Bouton.tsx';
import { Etat } from '../composants/Etat.tsx';
import { Feuille } from '../composants/Feuille.tsx';
import { Infobulle } from '../composants/Infobulle.tsx';
import { Zone } from '../composants/Zone.tsx';
import { ErreurRegie } from '../plateforme/plateforme.ts';
import { Cas } from './Cas.tsx';

const panne = new ErreurRegie({ code: 'disque', message: 'Le disque est plein. Libère de la place, puis réessaie.', reessayable: true });
const rien = () => {};

export function Etats() {
	const dire = useAvis();
	const [ouverte, setOuverte] = useState(false);
	const zones = [
		{ titre: 'En cours', etat: { confirme: false, lent: false, erreur: null }, vide: true },
		{ titre: 'En cours, long', etat: { confirme: false, lent: true, erreur: null }, vide: true },
		{ titre: 'Vide', etat: { confirme: true, lent: false, erreur: null }, vide: true },
		{ titre: 'En erreur', etat: { confirme: false, lent: false, erreur: panne }, vide: true },
		{ titre: 'Contenu', etat: { confirme: true, lent: false, erreur: null }, vide: false },
		{ titre: 'Contenu, relecture ratée', etat: { confirme: true, lent: false, erreur: panne }, vide: false },
		{ titre: 'Contenu, lecture longue', etat: { confirme: true, lent: true, erreur: null }, vide: false },
	];
	return (
		<section aria-label="États">
			<h2>États</h2>
			{zones.map(({ titre, etat, vide }) => (
				<Cas key={titre} titre={titre} large={titre.startsWith('Contenu, ')}><Zone etat={etat} vide={vide} siVide="Aucune vidéo pour le moment." reessayer={rien}><p>Le contenu de la zone.</p></Zone></Cas>
			))}
			<Cas titre="États d'une ligne"><Etat texte="Posée" genre="fait" /><Etat texte="À poser" genre="manque" /><Etat texte="En échec" genre="erreur" /><Etat texte="Sans objet" genre="neutre" /></Cas>
			<Cas titre="Couches flottantes">
				<div className="rangee">
					<Bouton onClick={() => dire('Enregistré.')}>Avis simple</Bouton>
					<Bouton onClick={() => dire('Vidéo retirée.', { annuler: rien })}>Avis avec annulation</Bouton>
					<Bouton onClick={() => dire('Le disque est plein.', { erreur: true })}>Avis d'erreur</Bouton>
					<Bouton onClick={() => setOuverte(true)}>Ouvrir une fenêtre</Bouton>
					<Infobulle texte="Le texte entier, au survol et au clavier."><button type="button" className="bouton normal">Infobulle</button></Infobulle>
				</div>
				{ouverte && <Feuille titre="Une fenêtre" quandFerme={() => setOuverte(false)} actions={<Bouton genre="fort" onClick={() => setOuverte(false)}>D'accord</Bouton>}><p>Son contenu.</p></Feuille>}
			</Cas>
		</section>
	);
}
