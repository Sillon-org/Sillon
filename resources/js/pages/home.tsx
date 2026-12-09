export default function Home() {
    return (
        <main className="flex min-h-screen flex-col items-start justify-center bg-bg p-8 font-sans text-ink">
            <h1 className="font-display text-5xl font-bold">Sillon</h1>
            <p className="mt-2 text-ink-muted">Découvre des hits et des artistes émergents.</p>

            <span className="mt-4 inline-block rounded-full bg-live px-3 py-1 text-sm font-semibold text-bg">
                Émergent
            </span>

            <a
                href="/sillon"
                className="mt-8 inline-flex min-h-11 items-center rounded-lg bg-accent px-5 font-semibold text-bg"
            >
                Découvrir
            </a>
        </main>
    );
}
