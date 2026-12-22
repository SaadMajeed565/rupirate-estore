import { Link, usePage } from '@inertiajs/react';
import { useEffect, useRef } from 'react';
import type { SharedProps } from '../../types';

export type AdminTab = { key: string; label: string; href: string; badgeKey?: string };

/**
 * Tab bar for the merged admin hubs (Markets, Shipping, Content &
 * appearance, Promotions & pricing, Developers, …). Tabs are real
 * links to `?tab=` URLs so old page URLs can redirect straight to a
 * tab and every tab stays deep-linkable. Each tab is still served by
 * its original handler, so permissions are unchanged.
 */
export default function AdminTabs({ tabs, active, label }: { tabs: AdminTab[]; active: string; label: string }) {
    const badges = usePage<SharedProps>().props.adminBadges ?? {};
    const activeRef = useRef<HTMLAnchorElement>(null);
    // On narrow screens the active tab can start off-screen (e.g.
    // Themes, the last Content tab); scroll it into view.
    useEffect(() => {
        activeRef.current?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    }, [active]);
    return (
        <nav
            aria-label={label}
            className="-mx-1 mb-6 overflow-x-auto px-1 [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
        >
            <div className="flex min-w-max gap-1 border-b border-[var(--color-line)]">
                {tabs.map((tab) => {
                    const isActive = tab.key === active;
                    const badge = tab.badgeKey ? (badges[tab.badgeKey] ?? 0) : 0;
                    return (
                        <Link
                            key={tab.key}
                            ref={isActive ? activeRef : undefined}
                            href={tab.href}
                            aria-current={isActive ? 'page' : undefined}
                            className={`-mb-px flex items-center gap-2 border-b-2 px-4 py-2.5 text-sm whitespace-nowrap transition ${
                                isActive
                                    ? 'border-[var(--color-moss)] font-medium text-[var(--color-ink)]'
                                    : 'border-transparent text-[var(--color-muted)] hover:text-[var(--color-ink)]'
                            }`}
                        >
                            {tab.label}
                            {badge > 0 && (
                                <span
                                    aria-label={`${badge} pending`}
                                    className="rounded-full bg-[var(--color-clay)] px-1.5 py-0.5 text-[10px] font-medium text-white"
                                >
                                    {badge}
                                </span>
                            )}
                        </Link>
                    );
                })}
            </div>
        </nav>
    );
}
