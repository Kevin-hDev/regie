// Le signe d'une nouvelle version : deux flèches en rond, découpées dans un disque.
import { useId } from 'react';

export function IconeVersion({ tourne }: { tourne: boolean }) {
	const [teinte, decoupe] = [useId(), useId()];
	return (
		<svg className={tourne ? 'icone icone-version tourne' : 'icone icone-version'} viewBox="0 0 24 24" aria-hidden>
			<linearGradient id={teinte} x1="0" y1="0" x2="1" y2="1"><stop className="clair" /><stop className="fonce" offset="1" /></linearGradient>
			<mask id={decoupe}>
				<rect width="24" height="24" fill="#fff" />
				<g className="fleches" fill="none" stroke="#000" strokeLinecap="round" strokeLinejoin="round">
					<path d="M4.65 14.05A7.6 7.6 0 0 1 18.2 7.55M18.55 4.45 18.2 7.55 15.1 7.15" />
					<path d="M19.35 9.95A7.6 7.6 0 0 1 5.8 16.45M5.45 19.55 5.8 16.45 8.9 16.85" />
				</g>
			</mask>
			<circle cx="12" cy="12" r="12" fill={`url(#${teinte})`} mask={`url(#${decoupe})`} />
		</svg>
	);
}
