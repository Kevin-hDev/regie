// La fenêtre : barre latérale repliable ; quand elle est étroite, la barre passe devant l'écran.
import { ArrowLeft, ArrowRight, PanelLeft } from 'lucide-react';
import { useEffect, useRef, useState, type KeyboardEvent, type MouseEvent, type ReactNode } from 'react';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { Poignee } from '../composants/Poignee.tsx';
import { lirePreference, noterPreference } from '../donnees/preferences.ts';
import { Barre } from './Barre.tsx';
import { BoutonsFenetre } from './BoutonsFenetre.tsx';
import { hauteurNotee, noterHauteur, useHauteurs } from './defilement.ts';
import { entrerDansEcran } from './entrer.ts';
import { precedent, suivant, useOnglets } from './onglets.ts';
import { RangeeOnglets } from './RangeeOnglets.tsx';
import { lien } from './route.ts';
import { useEtroit } from './useEtroit.ts';
import { LARGEUR_BARRE, MONTRER, PRECEDENT, REGLAGE_BARRE, REPLIER, SUIVANT } from '../textes/coquille.ts';
import './coquille.css';

const rubriqueOuverte = () => document.querySelector<HTMLElement>('.barre a[aria-current]');

export function Coquille({ chemin, apresLancement, children }: { chemin: string; apresLancement: boolean; children: ReactNode }) {
	const etroit = useEtroit();
	const onglet = useOnglets().choisi;
	const [garde, setGarde] = useState(() => lirePreference('barre') !== false);
	const [tiroir, setTiroir] = useState(false);
	const contenu = useRef<HTMLDivElement>(null);
	const ouverte = etroit ? tiroir : garde;
	const basculer = () => {
		if (etroit) return setTiroir(!tiroir);
		noterPreference('barre', !garde);
		setGarde(!garde);
	};
	// À l'ouverture de l'appli, le clavier attend ; après le premier lancement, il vient de l'écran d'avant.
	const premier = useRef(!apresLancement);
	/** Un clic ou Entrée dans la barre : le focus ira dans l'écran demandé. */
	const voulu = useRef(false);
	const abandonner = useRef(() => {});
	const entrer = () => {
		abandonner.current();
		// Aller sur la ligne choisie d'une liste la ferait défiler : l'onglet retrouvé garde sa hauteur.
		if (hauteurNotee()) contenu.current!.querySelector('main')?.focus({ preventScroll: true });
		else abandonner.current = entrerDansEcran(contenu.current!);
	};
	const rester = () => { setTiroir(false); entrer(); };
	useHauteurs(contenu, onglet);
	useEffect(() => {
		abandonner.current();
		// ↑ et ↓ changent d'écran en laissant le focus dans la barre : le tiroir reste alors ouvert.
		if (voulu.current || document.activeElement?.closest('.barre') == null) setTiroir(false);
		// Après un changement d'écran, le clavier et le lecteur d'écran repartent du nouvel écran, pas du haut de la page.
		if (!premier.current && (voulu.current || document.activeElement === document.body)) entrer();
		// Le retour arrière change d'écran sans la barre : si elle a le clavier, il suit la rubrique ouverte.
		else if (document.activeElement?.matches('.barre a:not([aria-current])')) rubriqueOuverte()?.focus();
		premier.current = false;
		voulu.current = false;
	}, [chemin, onglet]);
	// Le tiroir passe devant l'écran : le clavier y va aussi.
	useEffect(() => { if (tiroir) (rubriqueOuverte() ?? document.querySelector<HTMLElement>('.barre a'))?.focus(); }, [tiroir]);
	const clicRubrique = (evenement: MouseEvent) => {
		const vers = (evenement.target as Element).closest('a')?.getAttribute('href');
		if (vers && !evenement.metaKey && !evenement.ctrlKey && !evenement.shiftKey && !evenement.altKey) {
			if (vers === lien(chemin)) rester();
			else voulu.current = true;
		}
	};
	// ← depuis une liste en lignes revient à la barre ; une grille s'en sert elle-même.
	const versLaBarre = (evenement: KeyboardEvent) => {
		if (evenement.key !== 'ArrowLeft' || evenement.defaultPrevented || evenement.metaKey || evenement.ctrlKey || evenement.altKey || !(evenement.target as Element).closest('[role="listbox"]')) return;
		const ouverteEnBarre = rubriqueOuverte();
		if (ouverteEnBarre === null) return;
		evenement.preventDefault();
		ouverteEnBarre.focus();
	};

	return (
		<div className="appli" data-barre={!etroit && garde}>
			<div className="fenetre" data-tauri-drag-region>
				<BoutonIcone icone={PanelLeft} nom={ouverte ? REPLIER : MONTRER} aria-expanded={ouverte} onClick={basculer} />
				<BoutonIcone icone={ArrowLeft} nom={PRECEDENT} onClick={precedent} />
				<BoutonIcone icone={ArrowRight} nom={SUIVANT} onClick={suivant} />
			</div>
			<RangeeOnglets />
			{ouverte && <Barre chemin={chemin} flottante={etroit} quandFerme={rester} quandClic={clicRubrique} quandEntrer={rester} />}
			<div className="corps" ref={contenu} onKeyDown={versLaBarre} onScrollCapture={noterHauteur}>{children}</div>
			{/* Un repère de page autour de la poignée, sans boîte : le lecteur d'écran ne la trouve pas hors de tout repère. */}
			{!etroit && garde && (
				<section className="bord-barre" data-passe aria-label={REGLAGE_BARRE}>
					<Poignee nom={LARGEUR_BARRE} garde="barre" variable="--barre" zone=".barre" vers="droite" min={140} max={320} />
				</section>
			)}
			<BoutonsFenetre />
		</div>
	);
}
