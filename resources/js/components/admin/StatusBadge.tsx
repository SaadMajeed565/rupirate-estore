import type { PropsWithChildren } from 'react';

export type BadgeTone = 'moss' | 'amber' | 'sky' | 'indigo' | 'clay' | 'slate' | 'ink';

const tones: Record<BadgeTone, string> = {
    moss: 'bg-[#eef7f4] text-[#1f6f5c]',
    amber: 'bg-[#fbf3e2] text-[#96661c]',
    sky: 'bg-[#eaf1f7] text-[#2f5d86]',
    indigo: 'bg-[#eef0f8] text-[#4a4f8c]',
    clay: 'bg-[#f8efed] text-[#b45443]',
    slate: 'bg-[#f3efe8] text-[var(--color-muted)]',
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
