// La vidéo sur fond noir et ses commandes. Ce qui se pose sur l'image (points des retours) vient de children.
import { Maximize, Pause, Play, Repeat, SkipBack, StepBack, StepForward } from 'lucide-react';
import { useRef, type CSSProperties, type PointerEvent, type ReactNode } from 'react';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { useAvis } from '../composants/Avis.tsx';
import { useOnde } from '../son/useOnde.ts';
import { horloge } from '../textes/temps.ts';
import * as T from '../textes/video.ts';
import { Onde } from './Pistes.tsx';
import { ReglageSon } from './ReglageSon.tsx';
import { useInstant } from './useInstant.ts';
import type { Lecteur as LecteurVideo } from './useLecteur.ts';
import './lecteur.css';

type Props = {
	lecteur: LecteurVideo; adresse: string | null; affiche: string | null; /** Ce qui s'écrit quand il n'y a pas de fichier à lire. */ absence: ReactNode;
	/** Ce qui s'écrit quand le fichier ne se lit pas ici. */ illisible: ReactNode; /** Un son sans image. */ son?: boolean;
	/** Reçoit l'endroit touché, de 0 à 1. Sans elle, toucher l'image lit ou met en pause. */
	quandTouche?: (point: { x: number; y: number }) => void; children?: ReactNode;
};
type VideoApple = HTMLVideoElement & { webkitEnterFullscreen?: () => void };

function Instant({ lecteur }: { lecteur: LecteurVideo }) {
	return <span className="instant">{horloge(useInstant(lecteur, 0.1), { dixieme: true, long: lecteur.dureeS >= 3600 })}</span>;
}

function OndeSeule({ adresse }: { adresse: string }) {
	const { pics } = useOnde(adresse);
	return <><p>{T.SON_SEUL}</p>{pics && <Onde pics={pics} />}</>;
}

export function Lecteur({ lecteur, adresse, affiche, absence, illisible, son = false, quandTouche, children }: Props) {
	const cadre = useRef<HTMLDivElement>(null);
	const dire = useAvis();
	const { lecture, dureeS, panne, format, boucle } = lecteur;
	const lisible = adresse !== null && !panne;
	const toucher = (evenement: PointerEvent<HTMLElement>) => {
		if (!quandTouche) return lecteur.basculer();
		const { left, top, width, height } = evenement.currentTarget.getBoundingClientRect();
		const part = (valeur: number) => Math.round(Math.max(0, Math.min(1, valeur)) * 1000) / 1000;
		quandTouche({ x: part((evenement.clientX - left) / width), y: part((evenement.clientY - top) / height) });
	};
	const agrandir = () => {
		if (document.fullscreenElement !== null) return void document.exitFullscreen();
		if (cadre.current?.requestFullscreen) return void cadre.current.requestFullscreen().catch(() => dire(T.SANS_PLEIN_ECRAN, { erreur: true }));
		(lecteur.element() as VideoApple | null)?.webkitEnterFullscreen?.();
	};
	const image = (sens: number) => { lecteur.pause(); lecteur.aller(lecteur.instant() + sens * lecteur.imageS); };
	return (
		<section className="lecteur" aria-label={T.LECTEUR}>
			<div className="scene">
				<div ref={cadre} className={son && lisible ? 'cadre son' : 'cadre'} style={son && lisible ? undefined : ({ aspectRatio: format, '--format': format } as CSSProperties)}>
					{adresse !== null && <video className={son ? 'cache' : undefined} hidden={panne} ref={lecteur.poser} src={adresse} poster={affiche ?? undefined} playsInline preload="auto" aria-label="Vidéo" />}
					{son && lisible && <OndeSeule adresse={adresse} />}
					{!lisible && affiche !== null && <img src={affiche} alt="" />}
					{!lisible && <div className="sans-copie">{panne ? illisible : absence}</div>}
					{lisible && <div className="toucher" data-vise={quandTouche ? true : undefined} onPointerUp={toucher} />}
					{children}
				</div>
			</div>
			{lisible && (
				<div className="commandes" role="group" aria-label={T.COMMANDES}>
					<p><Instant lecteur={lecteur} /><span className="discret"> / {horloge(dureeS)}</span></p>
					<div className="centre">
						<BoutonIcone icone={SkipBack} nom={T.DEBUT} onClick={() => lecteur.aller(0)} />
						<BoutonIcone icone={StepBack} nom="Image précédente" touche="," onClick={() => image(-1)} />
						<BoutonIcone icone={lecture ? Pause : Play} className="lire" nom={lecture ? T.PAUSE : T.LIRE} touche="Espace" onClick={lecteur.basculer} />
						<BoutonIcone icone={StepForward} nom="Image suivante" touche="." onClick={() => image(1)} />
					</div>
					<div className="cote">
						<ReglageSon lecteur={lecteur} />
						<BoutonIcone icone={Repeat} nom={T.BOUCLE} aria-pressed={boucle} onClick={lecteur.changerBoucle} />
						<BoutonIcone icone={Maximize} nom={T.PLEIN_ECRAN} onClick={agrandir} />
					</div>
				</div>
			)}
		</section>
	);
}
