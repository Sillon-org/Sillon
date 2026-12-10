type Props = {
    titles: string[];
};

export default function Sillon({ titles }: Props) {
    return (
        <main className="min-h-screen bg-bg p-8 font-sans text-ink">
            <h1 className="font-display text-4xl font-bold">Sillon</h1>
            <p className="mt-1 text-ink-muted">Découvre des hits et des artistes émergents.</p>

            <span className="mt-4 inline-block rounded-full bg-live px-3 py-1 text-sm font-semibold text-bg">
                Émergent
            </span>

            <ul className="mt-6 space-y-3">
                {titles.map((title) => (
                    <li key={title} className="rounded-lg border border-line bg-surface p-4">
                        {title}
                    </li>
                ))}
            </ul>

            <p className="mt-6 font-mono text-ink-subtle">{titles.length} playlist(s)</p>

            <button type="button" className="mt-6 min-h-11 rounded-lg bg-accent px-5 font-semibold text-bg">
                Découvrir
            </button>
        </main>
    );
}
