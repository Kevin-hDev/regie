// Les gestes valables partout : « ? », « / », annuler, rétablir, noter une idée, et le zoom dans la fenêtre de l'appli.
import { Fragment, useEffect, useState } from 'react';
import { useAvis } from '../composants/Avis.tsx';
import { Feuille } from '../composants/Feuille.tsx';
import { useAnnulation } from '../donnees/useAnnulation.ts';
import { FeuilleIdee } from '../ecrans/idees/FeuilleIdee.tsx';
import { dansFenetre } from '../plateforme/dansFenetre.ts';
import { AIDE_TITRE, zoom } from '../textes/coquille.ts';
import { RACCOURCIS, chercher } from '../textes/raccourcis.ts';
import { idVideo, lireRoute, surUneVideo } from './route.ts';
import { useTouchesOnglets } from './useTouchesOnglets.ts';
import { appliquerZoom, changerZoom, sensDuZoom } from './zoom.ts';
import './raccourcis.css';

const SAISIES = 'input:not([type="range"]), textarea';

export function Raccourcis() {
	const [ouverts, setOuverts] = useState(false);
	const [idee, setIdee] = useState(false);
	const dire = useAvis();
	const { aller } = useAnnulation();
	useTouchesOnglets();
	// Dans la fenêtre seulement : un navigateur a son propre zoom.
	useEffect(() => {
		if (!dansFenetre()) return;
		const ajuster = () => appliquerZoom();
		ajuster();
		const surTouche = (evenement: KeyboardEvent) => {
			const sens = sensDuZoom(evenement);
			// Un montage garde ces touches pour ses pistes.
			if (sens === null || evenement.defaultPrevented) return;
			evenement.preventDefault();
			dire(zoom(changerZoom(sens)));
		};
		addEventListener('keydown', surTouche);
		addEventListener('resize', ajuster);
		return () => { removeEventListener('keydown', surTouche); removeEventListener('resize', ajuster); };
	}, [dire]);
	useEffect(() => {
		const surTouche = (evenement: KeyboardEvent) => {
			const { key, target, metaKey, ctrlKey, altKey, shiftKey } = evenement;
			// Dans un champ, ces touches écrivent, et Ctrl ou ⌘ Z défait la frappe.
			if (evenement.defaultPrevented || altKey || (target instanceof Element && target.closest(SAISIES) !== null) || document.querySelector('dialog[open]') !== null) return;
			const commande = metaKey || ctrlKey;
			// Un « Annuler » à l'écran dit ce qu'il défait : la touche ne défait pas autre chose.
			const { chemin } = lireRoute(location.hash);
			const video = surUneVideo(chemin) ? idVideo(chemin) || null : null;
			const defaire = () => { const propose = document.querySelector<HTMLElement>('.avis .annuler'); if (propose) propose.click(); else aller('annuler', video); };
			// Dans un navigateur, ⌘I appartient au navigateur.
			const noter = key.toLowerCase() === 'i' && !shiftKey && dansFenetre() ? () => setIdee(true) : undefined;
			const faire = commande ? (key.toLowerCase() !== 'z' ? noter : shiftKey ? () => aller('retablir', video) : defaire) : { '?': () => setOuverts(true), '/': chercher }[key];
			if (faire === undefined) return;
			evenement.preventDefault();
			faire();
		};
		addEventListener('keydown', surTouche);
		return () => removeEventListener('keydown', surTouche);
	}, [aller]);
	if (idee) return <FeuilleIdee genre="idee" quandFerme={() => setIdee(false)} />;
	if (!ouverts) return null;
	return (
		<Feuille titre={AIDE_TITRE} quandFerme={() => setOuverts(false)}>
			<div className="raccourcis">{RACCOURCIS.map(({ titre, touches }) => <section key={titre}><h3>{titre}</h3><dl>{touches.map(([noms, effet]) => <Fragment key={effet}><dt>{effet}</dt><dd>{noms.map((nom, rang) => <Fragment key={nom}>{rang > 0 && ' '}<kbd>{nom}</kbd></Fragment>)}</dd></Fragment>)}</dl></section>)}</div>
		</Feuille>
	);
}
