import { Link, usePage } from '@inertiajs/react';
import {
    ArrowLeft,
    Building2,
    Heart,
    LayoutDashboard,
    MapPin,
    ReceiptText,
    Settings,
    Store,
    Wallet,
} from 'lucide-react';
import type { LucideIcon } from 'lucide-react';
import { useEffect, useState } from 'react';
import type { PropsWithChildren } from 'react';
import type { SharedProps } from '../types';

type Props = PropsWithChildren<{ title: string; active?: string }>;

type NavItem = { href: string; key: string; label: string; icon: LucideIcon };
type NavGroup = { label: string; items: NavItem[] };

/**
 * Grouped account navigation — 8 items. Business/Seller entries are
 * conditional: members and sellers see their workspace; everyone else
 * gets one discoverable join entry instead. The old single-purpose
 * pages live as tabs inside Saved / Wallet & perks / Business /
 * Settings, and their URLs redirect to the tab.
 */
function navGroups(accountNav: SharedProps['accountNav']): NavGroup[] {
    const business: NavItem[] = [
        {
            href: '/account/business',
            key: 'business',
            label:
                accountNav?.company || (accountNav?.quoteCount ?? 0) > 0 ? 'Business' : 'Buy for business',
            icon: Building2,
        },
    ];
    if (accountNav?.sellerStatus) {
        business.push({ href: '/seller', key: 'seller', label: 'Seller dashboard', icon: Store });
    } else {
        business.push({ href: '/seller/apply', key: 'seller', label: 'Sell on Rupirate', icon: Store });
    }

    return [
        {
            label: 'Shopping',
            items: [
                { href: '/account', key: 'dashboard', label: 'Overview', icon: LayoutDashboard },
                { href: '/account/orders', key: 'orders', label: 'My orders', icon: ReceiptText },
                { href: '/account/saved', key: 'saved', label: 'Saved', icon: Heart },
                { href: '/account/addresses', key: 'addresses', label: 'Address book', icon: MapPin },
            ],
        },
        { label: 'Business', items: business },
        {
            label: 'Account',
            items: [
                { href: '/account/wallet', key: 'wallet', label: 'Wallet & perks', icon: Wallet },
                { href: '/account/settings', key: 'settings', label: 'Settings', icon: Settings },
            ],
        },
    ];
}

export default function AccountLayout({ title, active = 'dashboard', children }: Props) {
    const page = usePage<
        SharedProps & { status?: string | null } & { account?: { name: string; email: string; role: string } }
    >();
    const { name, status, theme, locale, direction, accountNav } = page.props as any;
    useEffect(() => {
        if (locale) document.documentElement.lang = locale;
        if (direction) document.documentElement.dir = direction;
    }, [locale, direction]);
    const account = page.props.account;
    const [menuOpen, setMenuOpen] = useState(false);
    const tokens = theme?.tokens;
    const themeStyle = tokens
        ? ({
              '--color-ink': tokens.ink,
              '--color-muted': tokens.muted,
              '--color-paper': tokens.paper,
              '--color-sand': tokens.sand,
              '--color-line': tokens.line,
              '--color-moss': tokens.moss,
              '--color-moss-dark': tokens.mossDark,
              '--color-clay': tokens.clay,
              '--color-surface': tokens.surface,
              '--color-panel': tokens.panel,
              '--color-canvas': tokens.canvas,
              '--radius-theme': theme.radius,
          } as React.CSSProperties)
        : undefined;
    return (
        <div
            data-theme={theme?.code || 'atelier'}
            data-headings={theme?.headings || 'serif'}
            style={themeStyle}
            className="min-h-screen bg-[var(--color-sand)] text-[var(--color-ink)]"
        >
            <div className="grid min-h-screen lg:h-screen lg:h-dvh lg:overflow-hidden lg:grid-cols-[280px_1fr]">
                <aside className="border-b border-[var(--color-line)] bg-panel lg:h-screen lg:overflow-y-auto lg:border-b-0 lg:border-r">
                    <div className="flex items-start justify-between px-6 py-7">
                        <div>
                            <Link href="/" className="font-serif text-3xl tracking-tight">
                                {theme?.logoText || name}
                            </Link>
                            <p className="mt-2 text-[11px] tracking-[0.22em] text-[var(--color-muted)] uppercase">
                                Customer panel
                            </p>
                        </div>
                        <button
                            type="button"
                            onClick={() => setMenuOpen((open) => !open)}
                            aria-expanded={menuOpen}
                            className="rounded-full border border-[var(--color-line)] bg-surface px-4 py-2 text-sm lg:hidden"
                        >
                            {menuOpen ? 'Close' : 'Menu'}
                        </button>
                    </div>
                    <nav className={`px-3 pb-6 ${menuOpen ? 'block' : 'hidden'} lg:block`}>
                        {navGroups(accountNav).map((group) => (
                            <div key={group.label} className="mb-5 last:mb-0">
                                <p className="px-3 pb-2 text-[10px] font-medium tracking-[0.18em] text-[var(--color-muted)] uppercase">
                                    {group.label}
                                </p>
                                {group.items.map((item) => {
                                    const Icon = item.icon;
                                    const isActive = active === item.key;
                                    return (
                                        <Link
                                            key={item.key}
                                            href={item.href}
                                            className={`mb-1 flex items-center gap-2.5 rounded-[2px] px-3 py-2.5 text-sm transition ${isActive ? 'bg-surface font-medium text-[var(--color-ink)] shadow-[inset_0_0_0_1px_var(--color-line)]' : 'text-[var(--color-muted)] hover:bg-surface/70 hover:text-[var(--color-ink)]'}`}
                                        >
                                            <Icon
                                                size={16}
                                                strokeWidth={1.7}
                                                className={isActive ? 'text-[var(--color-moss)]' : ''}
                                            />
                                            <span>{item.label}</span>
                                        </Link>
                                    );
                                })}
                            </div>
                        ))}
                    </nav>
                    <div
                        className={`border-t border-[var(--color-line)] px-6 py-6 ${menuOpen ? 'block' : 'hidden'} lg:block`}
                    >
                        {account && (
                            <div className="mb-5">
                                <p className="text-sm font-medium text-[var(--color-ink)]">{account.name}</p>
                                <p className="mt-1 text-xs text-[var(--color-muted)]">{account.email}</p>
                            </div>
                        )}
                    </div>
                </aside>
                <div className="min-w-0 lg:h-screen lg:overflow-y-auto">
                    <header className="flex flex-col gap-4 border-b border-[var(--color-line)] bg-[var(--color-paper)]/90 px-6 py-6 sm:flex-row sm:items-end sm:justify-between sm:px-8">
                        <div>
                            <p className="text-[11px] tracking-[0.2em] text-[var(--color-muted)] uppercase">Account</p>
                            <h1 className="mt-2 font-serif text-4xl tracking-tight">{title}</h1>
                        </div>
                        <Link
                            href="/"
                            className="inline-flex items-center gap-1.5 text-sm text-[var(--color-muted)] hover:text-[var(--color-ink)]"
                        >
                            <ArrowLeft size={15} strokeWidth={1.8} />
                            Back to store
                        </Link>
                    </header>
                    <main className="px-6 py-8 sm:px-8">
                        {status && (
                            <div className="mb-6 rounded-[2px] border border-success-line bg-success-soft px-4 py-3 text-sm text-success">
                                {status}
                            </div>
                        )}
                        {children}
                    </main>
                </div>
            </div>
        </div>
    );
}
