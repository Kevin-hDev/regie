// « ? » montre les raccourcis, « / » mène à la recherche. Dans l'appli installée, Régie prend son icône et son menu.
import { Fragment, useCallback, useEffect, useState } from 'react';
import { useAvis } from '../composants/Avis.tsx';
import { Feuille } from '../composants/Feuille.tsx';
import { usePlateforme } from '../plateforme/contexte.tsx';
import { useSynchro } from '../synchro/Synchro.tsx';
import { dessinerIcone } from './icone.ts';
import { RACCOURCIS, chercher, menuDuMac, montrerRaccourcis, suivreRaccourcis } from './raccourcis.ts';
import { appliquerZoom, changerZoom, sensDuZoom, type Sens } from './zoom.ts';
import './raccourcis.css';

const SAISIES = 'input:not([type="range"]), textarea';

export function Raccourcis() {
	const { ordinateur } = usePlateforme();
	const { lancer } = useSynchro();
	const [ouverts, setOuverts] = useState(false);
	const dire = useAvis();
	const zoomer = useCallback((sens: Sens) => dire(`Zoom ${changerZoom(sens)} %`), [dire]);
	// Dans l'appli installée seulement : un navigateur a son propre zoom.
	useEffect(() => {
		if (!ordinateur) return;
		const ajuster = () => appliquerZoom();
		ajuster();
		const surTouche = (evenement: KeyboardEvent) => {
			const sens = sensDuZoom(evenement);
			if (sens === null) return;
			evenement.preventDefault();
			zoomer(sens);
		};
		addEventListener('keydown', surTouche);
		addEventListener('resize', ajuster);
		return () => { removeEventListener('keydown', surTouche); removeEventListener('resize', ajuster); };
	}, [ordinateur, zoomer]);
	useEffect(() => suivreRaccourcis(() => setOuverts(true)), []);
	useEffect(() => {
		const surTouche = (evenement: KeyboardEvent) => {
			const { key, target, metaKey, ctrlKey, altKey } = evenement;
			if (metaKey || ctrlKey || altKey || evenement.defaultPrevented || (target instanceof Element && target.closest(SAISIES) !== null) || document.querySelector('dialog[open]') !== null) return;
			const faire = { '?': montrerRaccourcis, '/': chercher }[key];
			if (faire === undefined) return;
			evenement.preventDefault();
			faire();
		};
		addEventListener('keydown', surTouche);
		return () => removeEventListener('keydown', surTouche);
	}, []);
	useEffect(() => {
		// Sans son icône ni son menu, l'appli marche : la raison va dans la console.
		if (ordinateur) ordinateur.habiller(dessinerIcone(), menuDuMac(lancer, zoomer)).catch((cause: unknown) => console.warn('Icône et menu', cause));
	}, [ordinateur, lancer, zoomer]);
	if (!ouverts) return null;
	return (
		<Feuille titre="Raccourcis du clavier" quandFerme={() => setOuverts(false)}>
			<div className="raccourcis">{RACCOURCIS.map(({ titre, touches }) => <section key={titre}><h3>{titre}</h3><dl>{touches.map(([noms, effet]) => <Fragment key={effet}><dt>{effet}</dt><dd>{noms.map((nom, rang) => <Fragment key={nom}>{rang > 0 && ' '}<kbd>{nom}</kbd></Fragment>)}</dd></Fragment>)}</dl></section>)}</div>
		</Feuille>
	);
}
