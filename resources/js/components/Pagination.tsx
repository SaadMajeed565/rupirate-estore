import { Link } from '@inertiajs/react';
import type { Paginator } from '../types';

function decodeLabel(label: string): string {
    return label
        .replace(/&laquo;/g, '«')
        .replace(/&raquo;/g, '»')
        .replace(/&amp;/g, '&');
}

export default function Pagination<T>({ paginator }: { paginator: Paginator<T> }) {
    const { links, total, from, to, last_page } = paginator;

    if (last_page <= 1) {
        return (
            <div className="flex items-center justify-between border-t border-[var(--color-line)] px-6 py-4 text-xs text-[var(--color-muted)]">
                <span>
                    {total} {total === 1 ? 'result' : 'results'}
                </span>
            </div>
        );
    }

    return (
        <div className="flex flex-col gap-3 border-t border-[var(--color-line)] px-6 py-4 text-sm sm:flex-row sm:items-center sm:justify-between">
            <p className="text-xs text-[var(--color-muted)]">
                Showing {from ?? 0}–{to ?? 0} of {total}
            </p>
            <nav className="flex flex-wrap items-center gap-1" aria-label="Pagination">
                {links.map((link, index) => {
                    const label = decodeLabel(link.label);
                    if (!link.url) {
                        return (
                            <span
                                key={index}
                                className={`inline-flex min-w-8 items-center justify-center rounded-[2px] px-2.5 py-1.5 text-xs ${
                                    label === '...' ? 'text-[var(--color-muted)]' : 'text-[var(--color-muted)]/40'
                                }`}
                            >
                                {label}
                            </span>
                        );
                    }

                    return (
                        <Link
                            key={index}
                            href={link.url}
                            preserveScroll
                            className={`inline-flex min-w-8 items-center justify-center rounded-[2px] px-2.5 py-1.5 text-xs transition ${
                                link.active
                                    ? 'bg-[var(--color-ink)] font-medium text-white'
                                    : 'border border-[var(--color-line)] bg-surface text-[var(--color-muted)] hover:border-[var(--color-ink)] hover:text-[var(--color-ink)]'
                            }`}
                        >
                            {label}
                        </Link>
                    );
                })}
            </nav>
        </div>
    );
}
