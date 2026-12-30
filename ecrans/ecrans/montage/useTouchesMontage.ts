// Le clavier d'un montage. Il se tait là où on écrit, et sous une feuille ou un menu ouvert ; Espace est au lecteur.
import { useEffect, useRef } from 'react';
import { ECRITS, OUVERTS } from '../../lecteur/useEspace.ts';
import { A_FLECHES } from '../../lecteur/useTouches.ts';
import type { LecteurMontage } from '../../montage/useLecteurMontage.ts';
import type { Gestes } from './pistes/useGestesMontage.ts';
import type { Zoom } from './pistes/useZoom.ts';
import { demandeDe, type Demande } from './touches.ts';
import type { EtatMontage } from './useMontage.ts';

type Entree = { montage: EtatMontage; lecteur: LecteurMontage; /** null : le montage est vide, on ne peut qu'y coller. */ zoom: Zoom | null; gestes: Gestes; exporter: () => void; /** Un geste de la souris est en cours. */ occupe: boolean };
/** Celles-là se répètent tant qu'on les tient ; les autres couperaient ou supprimeraient à la chaîne. */
const SE_REPETENT: ReadonlySet<Demande['quoi']> = new Set(['image', 'deplacer', 'zoom']);

export function useTouchesMontage(entree: Entree): void {
	const ici = useRef(entree);
	ici.current = entree;
	useEffect(() => {
		/** Un déplacement se montre à chaque pas ; il part une seule fois, quand on lâche la touche. */
		let deplace = false;
		const poser = () => { if (deplace) { deplace = false; ici.current.montage.faire('deplacer'); } };
		const faire = (demande: Demande, repeat: boolean) => {
			const { montage, lecteur, zoom, gestes, exporter } = ici.current;
			if (zoom === null) return gestes.coller();
			switch (demande.quoi) {
				case 'image': lecteur.pause(); return lecteur.aller(lecteur.instant() + demande.images * lecteur.imageS);
				// Refusé une fois, il ne se redit pas tant que la touche est tenue.
				case 'deplacer': if (deplace || !repeat) deplace = gestes.deplacer(demande.images, demande.pistes) || deplace; return;
				case 'zoom': return demande.sens === 0 ? zoom.voirTout() : demande.sens > 0 ? zoom.agrandir() : zoom.reduire();
				case 'voirTout': return zoom.voirTout();
				case 'aimant': return montage.basculerAimant();
				case 'laisser': return montage.choisir(null);
				case 'exporter': return exporter();
				default: return gestes[demande.quoi]();
			}
		};
		const ecouter = (pourLeZoom: boolean) => (evenement: KeyboardEvent) => {
			const { target, key, repeat } = evenement;
			const demande = demandeDe(evenement);
			if (demande === null || (demande.quoi === 'zoom') !== pourLeZoom || evenement.defaultPrevented || !(target instanceof Element)) return;
			if (ici.current.zoom === null && demande.quoi !== 'coller') return;
			if (target.closest(ECRITS) !== null || document.querySelector(OUVERTS) !== null) return;
			// Une liste ou un curseur se sert lui-même des flèches.
			if (demande.quoi === 'image' && target.closest(A_FLECHES) !== null) return;
			const { choisis, tenu } = ici.current.montage;
			if (demande.quoi === 'laisser' && choisis.size === 0) return;
			// Du texte est surligné : c'est lui qu'on copie.
			if ((demande.quoi === 'copier' || demande.quoi === 'emporter') && getSelection()?.isCollapsed === false) return;
			evenement.preventDefault();
			// Tenu à la souris, un plan attend qu'on le lâche.
			if (((tenu || ici.current.occupe) && !deplace) || (repeat && !SE_REPETENT.has(demande.quoi))) return;
			if (demande.quoi !== 'deplacer') poser();
			faire(demande, repeat && key.startsWith('Arrow'));
		};
		const surRelache = ({ key }: KeyboardEvent) => { if (key === 'Alt' || key.startsWith('Arrow')) poser(); };
		// Avant `Raccourcis`, qui agrandirait toute l'appli.
		const surZoom = ecouter(true);
		const surTouche = ecouter(false);
		addEventListener('keydown', surZoom, true);
		addEventListener('keydown', surTouche);
		addEventListener('keyup', surRelache);
		addEventListener('blur', poser);
		return () => {
			removeEventListener('keydown', surZoom, true);
			removeEventListener('keydown', surTouche);
			removeEventListener('keyup', surRelache);
			removeEventListener('blur', poser);
		};
	}, []);
}
