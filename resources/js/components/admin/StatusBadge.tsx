import type { PropsWithChildren } from 'react';

export type BadgeTone = 'moss' | 'amber' | 'sky' | 'indigo' | 'clay' | 'slate' | 'ink';

const tones: Record<BadgeTone, string> = {
    moss: 'bg-success-soft text-moss',
    amber: 'bg-warning-soft text-warning',
    sky: 'bg-info-soft text-info',
    indigo: 'bg-info-soft text-info',
    clay: 'bg-danger-soft text-danger',
    slate: 'bg-sand text-[var(--color-muted)]',
    ink: 'bg-[var(--color-ink)] text-white',
};

export default function StatusBadge({
    tone = 'slate',
    children,
    dot = true,
}: PropsWithChildren<{ tone?: BadgeTone; dot?: boolean }>) {
    return (
        <span className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs capitalize ${tones[tone]}`}>
            {dot && <span className="h-1.5 w-1.5 rounded-full bg-current opacity-70" />}
            {children}
        </span>
    );
}
