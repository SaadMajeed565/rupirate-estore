export default function SocialButtons({ providers = [] }: { providers?: string[] }) {
    if (providers.length === 0) return null;
    return (
        <div className="mt-8">
            <div className="flex items-center gap-3 text-xs tracking-[0.18em] text-[var(--color-muted)] uppercase">
                <span className="h-px flex-1 bg-[var(--color-line)]" />
                Or continue with
                <span className="h-px flex-1 bg-[var(--color-line)]" />
            </div>
            <div className="mt-4 grid gap-2">
                {providers.map((provider) => (
                    <a
                        key={provider}
                        href={`/auth/${provider}/redirect`}
                        className="inline-flex w-full items-center justify-center rounded-full border border-[var(--color-line)] px-6 py-3 text-sm font-medium capitalize transition hover:border-[var(--color-ink)] hover:bg-surface"
                    >
                        Continue with {provider}
                    </a>
                ))}
            </div>
        </div>
    );
}
