import type { ReactNode } from 'react';

export function Cas({ titre, large = false, children }: { titre: string; large?: boolean; children: ReactNode }) {
	return <div className={large ? 'cas large' : 'cas'}><h3>{titre}</h3>{children}</div>;
}
