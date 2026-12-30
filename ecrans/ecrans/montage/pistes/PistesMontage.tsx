// Les pistes d'un montage : la vidéo, puis les voix, la musique et les bruitages, sur le même temps.
import { useEffect, useMemo, useState, type MouseEvent } from 'react';
import { pointDe, type Point } from '../../../composants/MenuContextuel.tsx';
import { graduationsEntre } from '../../../lecteur/graduations.ts';
import { Pistes } from '../../../lecteur/Pistes.tsx';
import type { LecteurMontage } from '../../../montage/useLecteurMontage.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { image } from '../../../textes/pistesMontage.ts';
import { horloge } from '../../../textes/temps.ts';
import '../../video/pistes/bande.css';
import type { DepuisVolets } from '../useDepuisVolets.ts';
import { useTouchesMontage } from '../useTouchesMontage.ts';
import type { EtatMontage } from '../useMontage.ts';
import { aMontrer } from './aMontrer.ts';
import { cibles, type Cible } from './gestes.ts';
import { MenuPiste } from './MenuPiste.tsx';
import { PistesDessus } from './PistesDessus.tsx';
import { OutilsMontage } from './OutilsMontage.tsx';
import { echelleNotee, noterEchelle } from './usePlace.ts';
import { PistesSons } from './PistesSons.tsx';
import { PisteVideo } from './PisteVideo.tsx';
import { useReserve, type Reserve } from './reserve.ts';
import { useClavierSuit } from './useClavierSuit.ts';
import { useGestesMontage } from './useGestesMontage.ts';
import { useSelection } from './useSelection.ts';
import { useZoom, type Zoom } from './useZoom.ts';
import './pistesMontage.css';

/** Ce que chaque piste reçoit. */
export type VuePistes = { montage: EtatMontage; lecteur: LecteurMontage; zoom: Zoom; /** Tout ce qui est choisi, quand il y en a plusieurs ; vide sinon. */ groupe: ReadonlySet<Id>; /** De combien la main tire le groupe ; null quand on ne le tient pas. */ ecartS: number | null; /** Ceux qui sont des boutons ; les autres sont seulement peints. */ montres: ReadonlySet<Id>; reserve: Reserve; /** Les plans et les sons tels qu'on les voit. */ poses: Cible[] };
/** Un repère écrit tous les 80 pixels au plus serré, et aucun que le bord droit couperait. */
const [ECART_PX, TEXTE_PX] = [80, 48];
const SANS_GROUPE: ReadonlySet<Id> = new Set();

type Props = { montage: EtatMontage; lecteur: LecteurMontage; retrouver: (media: Id) => void; depuis: DepuisVolets; exporter: () => void };
export function PistesMontage({ montage, lecteur, retrouver, depuis: { place, viser, viserDans }, exporter }: Props) {
	const { vu, choisi, choisir, choisis } = montage;
	const groupe = choisis.size > 1 ? choisis : SANS_GROUPE;
	const ecrit = vu.montage;
	const { images_par_s: ips } = ecrit.format;
	const zoom = useZoom({ lecteur, ips, tenu: montage.tenu, depart: echelleNotee(), noter: noterEchelle });
	const reserve = useReserve(vu);
	const gestes = useGestesMontage(montage, lecteur, zoom.montrer);
	const auClavier = useClavierSuit(ecrit, choisis);
	const [menu, setMenu] = useState<{ point: Point; id: Id } | null>(null);
	const poses = useMemo(() => cibles(ecrit), [ecrit]);
	const selection = useSelection({ montage, lecteur, zoom, poses, groupe });
	useTouchesMontage({ montage, lecteur, zoom, gestes, exporter, occupe: selection.occupe });
	const montres = useMemo(() => aMontrer(poses, zoom.vue, zoom.pxParS, new Set([choisi, auClavier])), [poses, zoom.vue, zoom.pxParS, choisi, auClavier]);
	const traits = useMemo(() => graduationsEntre(zoom.vue.deS, Math.min(zoom.vue.aS, zoom.porteeS - TEXTE_PX / zoom.pxParS), ECART_PX / zoom.pxParS, ips).map(({ s, image: rang }) => ({ instantS: s + rang / ips, texte: rang === 0 ? horloge(s, { long: s >= 3600 }) : image(rang) })), [zoom.vue, zoom.pxParS, zoom.porteeS, ips]);

	viser.current = viserDans(zoom.cadre, zoom);
	useEffect(() => () => { viser.current = null; }, [viser]);
	useEffect(() => {
		let avant = lecteur.instant();
		return lecteur.suivre(() => {
			const t = lecteur.instant();
			// En lecture, la tête tourne elle-même la page.
			if (t !== avant && !lecteur.lecture) zoom.montrer();
			avant = t;
		});
	});

	const surMenu = (evenement: MouseEvent) => {
		const id = selection.sous(evenement);
		// Un élément sans bouton n'a de menu que dans un groupe : il s'ouvre pour tout ce qui est choisi.
		const aLui = (evenement.target as Element).closest('.morceau') !== null;
		if (id == null || (!aLui && !groupe.has(id)) || vu.lecture_seule) return;
		evenement.preventDefault();
		if (!groupe.has(id)) choisir(id);
		setMenu({ point: pointDe(evenement), id });
	};
	const surMenuDe = menu && poses.find(({ id }) => id === menu.id);
	const vue: VuePistes = { montage, lecteur, zoom, groupe, ecartS: selection.ecartS, montres, reserve, poses };
	return (
		<div ref={selection.zone} className="pistes-montage" data-glisse={selection.ecartS !== null || undefined} onContextMenu={surMenu} {...selection.ecouteurs}>
			<Pistes lecteur={lecteur} reperes={[]} zoom={zoom.zoom} porteeS={zoom.porteeS} cadre={zoom.cadre} traits={traits} pas={[1 / ips, 5 / ips]} outils={<OutilsMontage montage={montage} lecteur={lecteur} zoom={zoom} gestes={gestes} />}>
				<PistesDessus {...vue} />
				<PisteVideo {...vue} retrouver={retrouver} coupeS={place !== null && place.son === null ? place.instantS : null} />
				{(['voix', 'musique', 'bruitage'] as const).map((sorte) => <PistesSons key={sorte} {...vue} sorte={sorte} apporte={place} />)}
				<span ref={selection.cerne} className="cerne" aria-hidden />
			</Pistes>
			{menu && surMenuDe && <MenuPiste montage={montage} cible={surMenuDe} point={menu.point} t={lecteur.instant()} gestes={gestes} retrouver={retrouver} fermer={() => setMenu(null)} />}
		</div>
	);
}
