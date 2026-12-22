import { Link, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { Scale, ShoppingBag, Truck, UserRound } from 'lucide-react';
import type { PropsWithChildren } from 'react';
import InstallPrompt from '../components/InstallPrompt';
import { formatMoney } from '../lib/money';
import type { SharedProps } from '../types';

export default function StoreLayout({ children }: PropsWithChildren) {
    const {
        name,
        cart,
        status,
        currency,
        exchangeRate,
        locale,
        direction,
        locales,
        currencies,
        freeShippingOverCents,
        compareCount,
        cookieConsent,
        footerPages,
        theme,
    } = usePage<SharedProps>().props;
    const [customizing, setCustomizing] = useState(false);
    const [analytics, setAnalytics] = useState(false);
    const [marketing, setMarketing] = useState(false);
    const [newsletterEmail, setNewsletterEmail] = useState('');

    function saveConsent(nextAnalytics: boolean, nextMarketing: boolean) {
        router.post('/cookie-consent', {
            analytics: nextAnalytics,
            marketing: nextMarketing,
            redirect_to: window.location.pathname + window.location.search,
        });
    }

    useEffect(() => {
        document.documentElement.lang = locale;
        document.documentElement.dir = direction;
    }, [locale, direction]);

    function switchPreference(field: 'locale_code' | 'currency_code', value: string) {
        router.post('/preferences', { [field]: value, redirect_to: window.location.pathname + window.location.search });
    }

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
              '--radius-theme': theme.radius,
          } as React.CSSProperties)
        : undefined;

    return (
        <div
            data-theme={theme?.code || 'atelier'}
            data-headings={theme?.headings || 'serif'}
            style={themeStyle}
            className="min-h-screen bg-[var(--color-paper)] text-[var(--color-ink)]"
        >
            {theme?.preview && (
                <div className="bg-[var(--color-ink)] px-5 py-2 text-center text-xs tracking-wide text-white">
                    Theme preview: {theme.name} — only visible in your admin session. Clear it from Admin, Themes.
                </div>
            )}
            <div className="border-b border-[var(--color-line)] bg-[var(--color-sand)]/90 backdrop-blur">
                <div className="mx-auto flex max-w-7xl items-center justify-between px-5 py-3 text-[11px] tracking-[0.22em] text-[var(--color-muted)] uppercase sm:px-8">
                    <p className="inline-flex items-center gap-1.5">
                        <Truck size={14} strokeWidth={1.7} className="text-[var(--color-moss)]" />
                        {theme?.announcement ||
                            (freeShippingOverCents != null
                                ? `Free shipping on orders over ${formatMoney(freeShippingOverCents, currency, exchangeRate)}`
                                : 'Shipping calculated at checkout')}
                    </p>
                    <p className="hidden sm:block">Built with Laravel Rust + Rupirate</p>
                </div>
            </div>

            <header className="sticky top-0 z-30 border-b border-[var(--color-line)]/80 bg-[var(--color-paper)]/92 backdrop-blur">
                <div className="mx-auto flex max-w-7xl items-center justify-between gap-6 px-5 py-5 sm:px-8">
                    <Link href="/" className="group flex items-baseline gap-2">
                        <span className="font-serif text-2xl tracking-tight text-[var(--color-ink)] sm:text-3xl">
                            {theme?.logoText || name}
                        </span>
                        <span className="hidden text-[10px] tracking-[0.28em] text-[var(--color-muted)] uppercase sm:inline">
                            marketplace
                        </span>
                    </Link>

                    <nav className="hidden items-center gap-8 text-sm text-[var(--color-muted)] md:flex">
                        <Link href="/" className="transition hover:text-[var(--color-ink)]">
                            Home
                        </Link>
                        <Link href="/products" className="transition hover:text-[var(--color-ink)]">
                            Shop
                        </Link>
                        <Link href="/about" className="transition hover:text-[var(--color-ink)]">
                            About
                        </Link>
                        <Link href="/contact" className="transition hover:text-[var(--color-ink)]">
                            Contact
                        </Link>
                    </nav>

                    <div className="flex items-center gap-3">
                        {locales.length > 1 && (
                            <select
                                aria-label="Language"
                                value={locale}
                                onChange={(e) => switchPreference('locale_code', e.target.value)}
                                className="rounded-full border border-[var(--color-line)] bg-transparent px-2 py-1.5 text-xs text-[var(--color-muted)]"
                            >
                                {locales.map((option) => (
                                    <option key={option.code} value={option.code}>
                                        {option.name}
                                    </option>
                                ))}
                            </select>
                        )}
                        {currencies.length > 1 && (
                            <select
                                aria-label="Currency"
                                value={currency}
                                onChange={(e) => switchPreference('currency_code', e.target.value)}
                                className="rounded-full border border-[var(--color-line)] bg-transparent px-2 py-1.5 text-xs text-[var(--color-muted)]"
                            >
                                {currencies.map((option) => (
                                    <option key={option.code} value={option.code}>
                                        {option.code}
                                    </option>
                                ))}
                            </select>
                        )}
                        <Link
                            href="/account"
                            className="hidden items-center gap-1.5 text-sm text-[var(--color-muted)] transition hover:text-[var(--color-ink)] sm:inline-flex"
                        >
                            <UserRound size={15} strokeWidth={1.7} />
                            Account
                        </Link>
                        {compareCount > 0 && (
                            <Link
                                href="/compare"
                                className="hidden items-center gap-1.5 text-sm text-[var(--color-muted)] transition hover:text-[var(--color-ink)] sm:inline-flex"
                            >
                                <Scale size={15} strokeWidth={1.7} />
                                Compare ({compareCount})
                            </Link>
                        )}
                        <Link
                            href="/cart"
                            className="inline-flex items-center gap-2 rounded-full border border-[var(--color-line)] px-4 py-2 text-sm transition hover:border-[var(--color-ink)] hover:bg-white"
                        >
                            <ShoppingBag size={15} strokeWidth={1.7} />
                            <span>Cart</span>
                            <span className="inline-flex min-w-5 items-center justify-center rounded-full bg-[var(--color-moss)] px-1.5 py-0.5 text-[10px] font-medium text-white">
                                {cart.count}
                            </span>
                        </Link>
                    </div>
                </div>
            </header>

            {status && (
                <div className="border-b border-[#d7e8e2] bg-[#eef7f4]">
                    <div className="mx-auto max-w-7xl px-5 py-3 text-sm text-[#1f5f4f] sm:px-8">{status}</div>
                </div>
            )}

            <main>{children}</main>
            <InstallPrompt />

            {!cookieConsent?.set && (
                <div className="fixed inset-x-0 bottom-0 z-40 border-t border-[var(--color-line)] bg-white/97 shadow-[0_-8px_30px_rgba(0,0,0,0.08)]">
                    <div className="mx-auto flex max-w-7xl flex-col gap-4 px-5 py-5 sm:px-8 lg:flex-row lg:items-center lg:justify-between">
                        <div className="max-w-2xl">
                            <p className="text-sm font-medium">Cookies on this store</p>
                            <p className="mt-1 text-sm leading-6 text-[var(--color-muted)]">
                                We use essential cookies for your cart and sign-in. With your permission we also use
                                analytics and marketing cookies. Change your choice any time under Account, Privacy.
                            </p>
                            {customizing && (
                                <div className="mt-3 flex flex-wrap gap-5 text-sm">
                                    <label className="flex items-center gap-2">
                                        <input type="checkbox" checked disabled /> Essential (always on)
                                    </label>
                                    <label className="flex items-center gap-2">
                                        <input
                                            type="checkbox"
                                            checked={analytics}
                                            onChange={(e) => setAnalytics(e.target.checked)}
                                        />{' '}
                                        Analytics
                                    </label>
                                    <label className="flex items-center gap-2">
                                        <input
                                            type="checkbox"
                                            checked={marketing}
                                            onChange={(e) => setMarketing(e.target.checked)}
                                        />{' '}
                                        Marketing
                                    </label>
                                </div>
                            )}
                        </div>
                        <div className="flex flex-wrap gap-2">
                            {customizing ? (
                                <button
                                    type="button"
                                    onClick={() => saveConsent(analytics, marketing)}
                                    className="rounded-[2px] bg-[var(--color-ink)] px-4 py-2.5 text-sm text-white"
                                >
                                    Save choices
                                </button>
                            ) : (
                                <button
                                    type="button"
                                    onClick={() => setCustomizing(true)}
                                    className="rounded-[2px] border border-[var(--color-line)] px-4 py-2.5 text-sm"
                                >
                                    Customize
                                </button>
                            )}
                            <button
                                type="button"
                                onClick={() => saveConsent(false, false)}
                                className="rounded-[2px] border border-[var(--color-line)] px-4 py-2.5 text-sm"
                            >
                                Reject non-essential
                            </button>
                            <button
                                type="button"
                                onClick={() => saveConsent(true, true)}
                                className="rounded-[2px] bg-[var(--color-ink)] px-4 py-2.5 text-sm text-white"
                            >
                                Accept all
                            </button>
                        </div>
                    </div>
                </div>
            )}

            <footer className="mt-20 border-t border-[var(--color-line)] bg-[#f4f0ea]">
                <div className="mx-auto grid max-w-7xl gap-10 px-5 py-14 sm:px-8 md:grid-cols-4">
                    <div className="md:col-span-2">
                        <p className="font-serif text-3xl tracking-tight">{name}</p>
                        <p className="mt-4 max-w-md text-sm leading-7 text-[var(--color-muted)]">
                            A modern commerce experience built on Laravel Rust. Fast by nature, designed with care, and
                            ready for real storefronts.
                        </p>
                    </div>
                    <div>
                        <p className="text-xs font-medium tracking-[0.2em] text-[var(--color-muted)] uppercase">Shop</p>
                        <ul className="mt-4 space-y-3 text-sm text-[var(--color-muted)]">
                            <li>
                                <Link href="/products" className="hover:text-[var(--color-ink)]">
                                    All products
                                </Link>
                            </li>
                            <li>
                                <Link href="/cart" className="hover:text-[var(--color-ink)]">
                                    Cart
                                </Link>
                            </li>
                            <li>
                                <Link href="/checkout" className="hover:text-[var(--color-ink)]">
                                    Checkout
                                </Link>
                            </li>
                        </ul>
                    </div>
                    <div>
                        <p className="text-xs font-medium tracking-[0.2em] text-[var(--color-muted)] uppercase">
                            Company
                        </p>
                        <ul className="mt-4 space-y-3 text-sm text-[var(--color-muted)]">
                            <li>
                                <Link href="/about" className="hover:text-[var(--color-ink)]">
                                    About
                                </Link>
                            </li>
                            <li>
                                <Link href="/contact" className="hover:text-[var(--color-ink)]">
                                    Contact
                                </Link>
                            </li>
                            <li>
                                <Link href="/seller/apply" className="hover:text-[var(--color-ink)]">
                                    Sell on Rupirate
                                </Link>
                            </li>
                            <li>
                                <Link href="/shipping-returns" className="hover:text-[var(--color-ink)]">
                                    Shipping &amp; returns
                                </Link>
                            </li>
                            {(footerPages ?? []).map((page) => (
                                <li key={page.slug}>
                                    <Link href={`/pages/${page.slug}`} className="hover:text-[var(--color-ink)]">
                                        {page.title}
                                    </Link>
                                </li>
                            ))}
                        </ul>
                        <p className="mt-8 text-xs font-medium tracking-[0.2em] text-[var(--color-muted)] uppercase">
                            Newsletter
                        </p>
                        <form
                            className="mt-4 flex max-w-xs gap-2"
                            onSubmit={(e) => {
                                e.preventDefault();
                                router.post('/newsletter/subscribe', {
                                    email: newsletterEmail,
                                    source: 'footer',
                                    redirect_to: window.location.pathname + window.location.search,
                                });
                                setNewsletterEmail('');
                            }}
                        >
                            <input
                                type="email"
                                required
                                value={newsletterEmail}
                                onChange={(e) => setNewsletterEmail(e.target.value)}
                                placeholder="Email address"
                                className="w-full rounded-[2px] border border-[var(--color-line)] bg-white px-3 py-2 text-sm outline-none focus:border-[var(--color-moss)]"
                            />
                            <button className="shrink-0 rounded-full bg-[var(--color-moss)] px-4 py-2 text-sm font-medium text-white">
                                Join
                            </button>
                        </form>
                        <p className="mt-2 text-xs text-[var(--color-muted)]">
                            We email a confirmation link first — no spam.
                        </p>
                    </div>
                </div>
                <div className="border-t border-[var(--color-line)] px-5 py-5 text-center text-xs tracking-[0.12em] text-[var(--color-muted)] uppercase sm:px-8">
                    © {new Date().getFullYear()} {name}. All rights reserved.
                </div>
            </footer>
        </div>
    );
}
