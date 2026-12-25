// La vidéo sur fond noir et ses commandes. Ce qui se pose sur l'image (points des retours) vient de children.
import { Gauge, Maximize, Pause, Play, SkipBack, StepBack, StepForward, Volume2, VolumeX } from 'lucide-react';
import { useRef, type PointerEvent, type ReactNode } from 'react';
import { Bouton, BoutonIcone } from '../composants/Bouton.tsx';
import { Menu } from '../composants/Menu.tsx';
import { Message } from '../composants/Zone.tsx';
import { useAvis } from '../composants/Avis.tsx';
import { horloge } from '../textes/temps.ts';
import { useInstant } from './useInstant.ts';
import { IMAGE_S, VITESSES, type Lecteur as LecteurVideo } from './useLecteur.ts';
import './lecteur.css';

type Props = {
	lecteur: LecteurVideo; adresse: string | null; affiche: string | null; /** Ce qui s'écrit quand il n'y a pas de copie. */ absence: ReactNode;
	/** Reçoit l'endroit touché, de 0 à 1. Sans elle, toucher l'image lit ou met en pause. */
	quandTouche?: (point: { x: number; y: number }) => void; children?: ReactNode;
};
type VideoApple = HTMLVideoElement & { webkitEnterFullscreen?: () => void };

function Instant({ lecteur }: { lecteur: LecteurVideo }) {
	return <span className="instant">{horloge(useInstant(lecteur, 0.1), { dixieme: true })}</span>;
}

export function Lecteur({ lecteur, adresse, affiche, absence, quandTouche, children }: Props) {
	const cadre = useRef<HTMLDivElement>(null);
	const dire = useAvis();
	const { lecture, vitesse, muet, dureeS, panne } = lecteur;
	const toucher = (evenement: PointerEvent<HTMLElement>) => {
		if (!quandTouche) return lecteur.basculer();
		const { left, top, width, height } = evenement.currentTarget.getBoundingClientRect();
		const part = (valeur: number) => Math.round(Math.max(0, Math.min(1, valeur)) * 1000) / 1000;
		quandTouche({ x: part((evenement.clientX - left) / width), y: part((evenement.clientY - top) / height) });
	};
	const agrandir = () => {
		if (document.fullscreenElement !== null) return void document.exitFullscreen();
		if (cadre.current?.requestFullscreen) return void cadre.current.requestFullscreen().catch(() => dire("Le plein écran n'est pas permis ici.", { erreur: true }));
		(lecteur.element() as VideoApple | null)?.webkitEnterFullscreen?.();
	};
	const pas = (sens: number) => { lecteur.pause(); lecteur.aller(lecteur.instant() + sens * IMAGE_S); };
	return (
		<section className="lecteur" aria-label="Lecteur">
			<div className="scene">
				<div ref={cadre} className="cadre" style={{ aspectRatio: lecteur.format }}>
					{adresse !== null && <video hidden={panne} ref={lecteur.poser} src={adresse} poster={affiche ?? undefined} playsInline preload="auto" aria-label="Vidéo" />}
					{(adresse === null || panne) && affiche !== null && <img src={affiche} alt="" />}
					{(adresse === null || panne) && <div className="sans-copie">{panne ? <Message texte="Cette copie ne se lit pas ici." action={<Bouton onClick={lecteur.recharger}>Réessayer</Bouton>} /> : absence}</div>}
					{adresse !== null && !panne && <div className="toucher" data-vise={quandTouche ? true : undefined} onPointerUp={toucher} />}
					{children}
				</div>
			</div>
			{adresse !== null && !panne && (
				<div className="commandes" role="group" aria-label="Commandes de lecture">
					<p><Instant lecteur={lecteur} /><span className="discret"> / {horloge(dureeS)}</span></p>
					<div className="centre">
						<BoutonIcone icone={SkipBack} nom="Revenir au début" onClick={() => lecteur.aller(0)} />
						<BoutonIcone icone={StepBack} nom="Image précédente" touche="←" onClick={() => pas(-1)} />
						<BoutonIcone icone={lecture ? Pause : Play} className="lire" nom={lecture ? 'Pause' : 'Lire'} touche="Espace" onClick={lecteur.basculer} />
						<BoutonIcone icone={StepForward} nom="Image suivante" touche="→" onClick={() => pas(1)} />
					</div>
					<div className="cote">
						<Menu nom={`Vitesse : ${String(vitesse).replace('.', ',')}`} icone={Gauge} actif={vitesse !== 1} sections={[{ titre: 'Vitesse de lecture', unSeul: true, entrees: VITESSES.map((valeur) => ({ cle: String(valeur), texte: `× ${String(valeur).replace('.', ',')}`, coche: valeur === vitesse, faire: () => lecteur.changerVitesse(valeur) })) }]} />
						<BoutonIcone icone={muet ? VolumeX : Volume2} nom={muet ? 'Remettre le son' : 'Couper le son'} aria-pressed={muet} onClick={lecteur.changerMuet} />
						<BoutonIcone icone={Maximize} nom="Plein écran" onClick={agrandir} />
					</div>
				</div>
			)}
		</section>
	);
}
