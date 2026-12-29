// Le lecteur du montage : l'image, ce qui l'empêche de s'afficher, et ses commandes.
import { Maximize, Pause, Play, SkipBack, StepBack, StepForward } from 'lucide-react';
import { useRef, useState, type CSSProperties, type ReactNode } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import '../../lecteur/lecteur.css';
import { BoutonMuet } from '../../lecteur/ReglageSon.tsx';
import { useEspace } from '../../lecteur/useEspace.ts';
import { useInstant } from '../../lecteur/useInstant.ts';
import { planA } from '../../montage/temps.ts';
import type { LecteurMontage } from '../../montage/useLecteurMontage.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/montage.ts';
import { horloge } from '../../textes/temps.ts';
import * as V from '../../textes/video.ts';
import { ZonesCachees } from '../video/controle/ZonesCachees.tsx';
import { MenuFormat, MenuZones, zonesConnues } from './ChoixDuLecteur.tsx';
import { introuvable } from './introuvable.ts';
import type { EtatMontage } from './useMontage.ts';

/** `children` : ce qui se pose sur l'image, à ses dimensions. */
export function Lecteur({ montage, lecteur, children }: { montage: EtatMontage; lecteur: LecteurMontage; children?: ReactNode }) {
	const { vu } = montage;
	const cadre = useRef<HTMLDivElement>(null);
	const [zones, montrerZones] = useState<Reseau | null>(null);
	const dire = useAvis();
	const instant = useInstant(lecteur, 0.1);
	const plan = planA(vu.montage, instant)?.plan;
	const media = plan === undefined ? undefined : vu.medias[plan.media];
	const enPreparation = media !== undefined && media.legere === null && media.original === null;
	const image = (sens: number) => { lecteur.pause(); lecteur.aller(lecteur.instant() + sens * lecteur.imageS); };
	useEspace(lecteur.basculer);
	const message = lecteur.panne ? T.PANNE : media?.panne ?? (introuvable(media) ? T.INTROUVABLE : enPreparation ? T.PREPARE : null);
	return (
		<section className="lecteur" aria-label={V.LECTEUR}>
			<div className="scene">
				<div ref={cadre} className="cadre" style={{ aspectRatio: lecteur.format, '--format': lecteur.format } as CSSProperties}>
					<canvas ref={lecteur.toile} role="img" aria-label={vu.montage.plans.length === 0 ? T.LECTEUR_VIDE : V.VIDEO} />
					{zones !== null && zonesConnues(vu.montage) && <ZonesCachees reseau={zones} />}
					{children}
					{message !== null && <div className="sans-copie" role="status"><p>{fr(message)}</p>{lecteur.panne && <Bouton onClick={lecteur.recharger}>{T.RELANCER}</Bouton>}</div>}
				</div>
			</div>
			<div className="commandes" role="group" aria-label={V.COMMANDES}>
				<p><span className="instant">{horloge(instant, { dixieme: true })}</span><span className="discret"> / {horloge(lecteur.dureeS)}</span></p>
				<div className="centre">
					<BoutonIcone icone={SkipBack} nom={V.DEBUT} onClick={() => lecteur.aller(0)} />
					<BoutonIcone icone={StepBack} nom={V.IMAGE_PRECEDENTE} touche="←" onClick={() => image(-1)} />
					<BoutonIcone icone={lecteur.lecture ? Pause : Play} className="lire" nom={lecteur.lecture ? V.PAUSE : V.LIRE} touche={V.ESPACE} onClick={lecteur.basculer} />
					<BoutonIcone icone={StepForward} nom={V.IMAGE_SUIVANTE} touche="→" onClick={() => image(1)} />
				</div>
				<div className="cote">
					<MenuZones montage={vu.montage} montrees={zones} montrer={montrerZones} />
					<MenuFormat montage={montage} />
					<BoutonMuet lecteur={lecteur} />
					<BoutonIcone icone={Maximize} nom={V.PLEIN_ECRAN} onClick={() => void (document.fullscreenElement ? document.exitFullscreen() : cadre.current?.requestFullscreen?.()?.catch(() => dire(V.SANS_PLEIN_ECRAN, { erreur: true })))} />
				</div>
			</div>
		</section>
	);
}
