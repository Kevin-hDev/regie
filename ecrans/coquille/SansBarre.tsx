import type { ReactNode } from 'react';
import './coquille.css';

/** La fenêtre sans barre latérale : le premier lancement, et l'attente des premières données. */
export function SansBarre({ children }: { children: ReactNode }) {
	return <div className="appli" data-barre="false"><div className="corps">{children}</div></div>;
}
