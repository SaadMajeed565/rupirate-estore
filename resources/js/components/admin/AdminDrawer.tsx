import { X } from 'lucide-react';
import { useEffect } from 'react';
import type { PropsWithChildren } from 'react';

/**
 * Right-hand drawer for small create/edit forms (brands, families,
 * channels, locales, currencies, shipping zones, tax, payments,
 * customer groups) so a 3-field record no longer costs a page
 * navigation. Full width on small screens.
 */
export default function AdminDrawer({
    title,
    open,
    onClose,
    children,
}: PropsWithChildren<{ title: string; open: boolean; onClose: () => void }>) {
    useEffect(() => {
        if (!open) return;
        const onKey = (event: KeyboardEvent) => {
            if (event.key === 'Escape') onClose();
        };
        window.addEventListener('keydown', onKey);
        return () => window.removeEventListener('keydown', onKey);
    }, [open, onClose]);

    if (!open) return null;
    return (
        <div className="fixed inset-0 z-50" role="dialog" aria-modal="true" aria-label={title}>
            <button
                type="button"
                aria-label="Close"
                onClick={onClose}
                className="absolute inset-0 h-full w-full cursor-default bg-black/40"
            />
            <div className="absolute inset-y-0 right-0 flex w-full max-w-xl flex-col bg-[var(--color-paper)] shadow-xl">
                <div className="flex items-center justify-between border-b border-[var(--color-line)] px-6 py-4">
                    <h2 className="font-serif text-2xl tracking-tight text-[var(--color-ink)]">{title}</h2>
                    <button
                        type="button"
                        onClick={onClose}
                        aria-label="Close drawer"
                        className="inline-flex h-9 w-9 items-center justify-center rounded-full border border-[var(--color-line)] bg-surface text-[var(--color-muted)] transition hover:border-[var(--color-ink)] hover:text-[var(--color-ink)]"
                    >
                        <X size={16} strokeWidth={1.8} />
                    </button>
                </div>
                <div className="flex-1 overflow-y-auto px-6 py-6">{children}</div>
            </div>
        </div>
    );
}
