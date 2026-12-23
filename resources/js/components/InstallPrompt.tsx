import { useEffect, useState } from 'react';

type BeforeInstallPromptEvent = Event & {
    prompt: () => Promise<void>;
    userChoice: Promise<{ outcome: 'accepted' | 'dismissed' }>;
};

const DISMISSED_KEY = 'rupirate-install-dismissed';

/**
 * PWA install prompt: shows only when the browser offers installation
 * (beforeinstallprompt) and the visitor has not dismissed it before.
 */
export default function InstallPrompt() {
    const [deferred, setDeferred] = useState<BeforeInstallPromptEvent | null>(null);

    useEffect(() => {
        if (window.localStorage.getItem(DISMISSED_KEY)) return;
        const onPrompt = (event: Event) => {
            event.preventDefault();
            setDeferred(event as BeforeInstallPromptEvent);
        };
        const onInstalled = () => setDeferred(null);
        window.addEventListener('beforeinstallprompt', onPrompt);
        window.addEventListener('appinstalled', onInstalled);
        return () => {
            window.removeEventListener('beforeinstallprompt', onPrompt);
            window.removeEventListener('appinstalled', onInstalled);
        };
    }, []);

    if (!deferred) return null;

    async function install() {
        if (!deferred) return;
        await deferred.prompt();
        const choice = await deferred.userChoice;
        if (choice.outcome === 'dismissed') window.localStorage.setItem(DISMISSED_KEY, '1');
        setDeferred(null);
    }

    function dismiss() {
        window.localStorage.setItem(DISMISSED_KEY, '1');
        setDeferred(null);
    }

    return (
        <div className="fixed right-4 bottom-4 z-40 flex max-w-xs items-center gap-3 rounded-[2px] border border-[var(--color-line)] bg-surface px-4 py-3 shadow-[0_8px_30px_rgba(0,0,0,0.12)]">
            <img src="/icons/icon-192.png" alt="" className="h-10 w-10 shrink-0 rounded-[8px]" />
            <div className="min-w-0">
                <p className="text-sm font-medium">Install this store</p>
                <p className="text-xs text-[var(--color-muted)]">Faster repeat visits, works offline for browsing.</p>
                <div className="mt-2 flex gap-2">
                    <button
                        type="button"
                        onClick={install}
                        className="rounded-full bg-[var(--color-moss)] px-3.5 py-1.5 text-xs font-medium text-white"
                    >
                        Install
                    </button>
                    <button
                        type="button"
                        onClick={dismiss}
                        className="rounded-full px-3 py-1.5 text-xs text-[var(--color-muted)] underline underline-offset-4"
                    >
                        Not now
                    </button>
                </div>
            </div>
        </div>
    );
}
