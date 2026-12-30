// Au-dessus de la vidéo : les rangées de ce qui est posé sur l'image, puis les sous-titres. Un dessus se tire et se raccourcit ; un sous-titre suit la voix.
import { Captions, Image as IconeImage, Type } from 'lucide-react';
import { useRef, type CSSProperties, type MouseEvent, type PointerEvent } from 'react';
import { Piste, balayer, instantSous, partDe } from '../../../lecteur/Pistes.tsx';
import { mediaDe } from '../../../montage/temps.ts';
import type { Dessus } from '../../../plateforme/contrat/Dessus.ts';
import { virgules } from '../../../langue/ponctuation.ts';
import { fr } from '../../../textes/francais.ts';
import { INTROUVABLE } from '../../../textes/montage.ts';
import { etendue } from '../../../textes/musique.ts';
import * as T from '../../../textes/montageDessus.ts';
import { horloge } from '../../../textes/temps.ts';
import { SEUIL_COLLE_PX } from '../../video/pistes/PistesMusique.tsx';
import { useGlisser } from '../../video/pistes/useGlisser.ts';
import { rangeeDessus, SOUS_TITRES } from './cerner.ts';
import { Etroits } from './Etroits.tsx';
import { cibles, type Cible } from './gestes.ts';
import { tirer, type Prise } from './gestesDessus.ts';
import type { VuePistes } from './PistesMontage.tsx';
import { rangees } from './rangees.ts';
import './pistesDessus.css';

type Posee = Extract<Cible, { genre: 'texte' | 'image' }>;
type Tirage = { id: string; prise: Prise; ecartS: number; aimants: number[]; seuilS: number };
const ICONES = { texte: Type, image: IconeImage, 'sous-titre': Captions };

export function PistesDessus({ montage, lecteur, zoom, groupe, ecartS, montres, poses }: VuePistes) {
	const { vu: { montage: ecrit, lecture_seule: fige }, base, choisi, choisir, aimant } = montage;
	const zone = useRef<HTMLDivElement>(null);
	const dernier = useRef<Tirage | null>(null);
	/** Les rangées gardent leur place tant qu'on tient : sinon le morceau sauterait sous la main. */
	const auRepos = useRef<string[][]>([]);
	const calcul = (tirage: Tirage) => {
		const dessus = montage.actuel().montage.dessus.find(({ id }) => id === tirage.id);
		return dessus === undefined ? [] : [{ quoi: 'poser_dessus' as const, dessus: tirer(montage.actuel().montage, dessus, tirage.prise, tirage.ecartS, tirage.aimants, tirage.seuilS), rang: null }];
	};
	const { tire, prendre, ecouteurs } = useGlisser<{ id: string; prise: Prise }>(zone, {
		bouger: ({ id, prise }, dx) => {
			const autres = cibles(base.montage).filter((cible) => cible.id !== id).flatMap(({ debutS, finS }) => [debutS, finS]);
			dernier.current = { id, prise, ecartS: dx / zoom.pxParS, aimants: [lecteur.instant(), 0, ...autres], seuilS: aimant ? SEUIL_COLLE_PX / zoom.pxParS : 0 };
			const changements = calcul(dernier.current);
			if (changements.length === 0) return false;
			montage.essayer(changements);
			return true;
		},
		oublier: montage.abandonner,
		lacher: ({ id, prise }) => {
			if (dernier.current === null) return;
			choisir(id);
			montage.faire(prise === 'corps' ? 'deplacer' : 'raccourcir', calcul(dernier.current));
		},
	}, zoom.cadre);
	const saisir = (evenement: PointerEvent, id: string, prise: Prise) => {
		if (evenement.pointerType === 'touch' && choisi !== id) return;
		evenement.stopPropagation();
		dernier.current = null;
		prendre(evenement, { id, prise });
	};

	const dessus = poses.filter((pose): pose is Posee => pose.genre === 'texte' || pose.genre === 'image');
	const soustitres = poses.filter((pose) => pose.genre === 'sous-titre');
	const tient = tire !== null || ecartS !== null;
	const faites = tient ? auRepos.current.map((ids) => ids.flatMap((id) => dessus.find((un) => un.id === id) ?? [])) : rangees(dessus);
	if (!tient) auRepos.current = faites.map((rangee) => rangee.map((un) => un.id));
	const nomDe = ({ contenu }: Dessus) => (contenu.sorte === 'texte' ? contenu.texte : mediaDe(ecrit, contenu.media)?.nom ?? INTROUVABLE);
	const dit = (cible: Cible, nom: string) => fr(virgules([etendue(nom, horloge(cible.debutS, { dixieme: true }), horloge(cible.finS, { dixieme: true }))]));

	const morceau = (cible: Cible, nom: string, rang: number) => {
		const Icone = ICONES[cible.genre as keyof typeof ICONES];
		const libre = !fige && cible.genre !== 'sous-titre';
		const siennes = choisi === cible.id || groupe.has(cible.id);
		const style: CSSProperties = { left: partDe(cible.debutS, zoom.porteeS), width: partDe(cible.finS - cible.debutS, zoom.porteeS) };
		const bout = (prise: Prise) => <span className="bout" data-bout={prise} aria-hidden onPointerDown={(evenement) => saisir(evenement, cible.id, prise)} />;
		return (
			<div key={`${cible.id} ${rang}`} className={`morceau dessus ${cible.genre}`} data-choisi={siennes || undefined} style={style}>
				<button type="button" className="morceau-corps" data-partie={cible.id} aria-pressed={siennes} aria-label={dit(cible, nom)} onClick={() => choisir(cible.id)} onPointerDown={libre ? (evenement) => saisir(evenement, cible.id, 'corps') : undefined}>
					<span className="morceau-nom" aria-hidden><Icone className="icone petite" /><span className="coupe">{nom}</span></span>
				</button>
				{choisi === cible.id && libre && <>{bout('debut')}{bout('fin')}</>}
			</div>
		);
	};
	const choisirSous = (parmi: Cible[]) => (evenement: MouseEvent) => {
		const t = instantSous(evenement, zoom.porteeS);
		choisir(parmi.findLast((cible) => t >= cible.debutS && t < cible.finS)?.id ?? null);
	};
	const rail = (rangee: string, nom: string, classe: string, parmi: Cible[], nomPose: (cible: Cible) => string) => (
		<Piste key={nom} nom={nom} className={`dessus-piste ${classe}`} data-rangee={rangee}>
			<div className="balayage" {...balayer(lecteur, zoom.porteeS)} onClick={choisirSous(parmi)} />
			{parmi.map((cible, rang) => (montres.has(cible.id) ? morceau(cible, nomPose(cible), rang) : null))}
			<Etroits parmi={parmi} groupe={groupe} montres={montres} zoom={zoom} />
		</Piste>
	);
	return (
		<div ref={zone} className="pistes-dessus" data-glisse={tire !== null || undefined} {...ecouteurs}>
			{faites.map((rangee, rang) => rail(rangeeDessus(rang), T.parDessus(faites.length - rang), 'par-dessus', rangee, (cible) => nomDe((cible as Posee).dessus)))}
			{soustitres.length > 0 && rail(SOUS_TITRES, T.SOUS_TITRES, 'sous-titres', soustitres, (cible) => (cible.genre === 'sous-titre' ? cible.phrase.mots.map(({ texte }) => texte).join(' ') : ''))}
		</div>
	);
}
