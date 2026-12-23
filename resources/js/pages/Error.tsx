interface Props {
    error: {
        status: number;
        message: string;
    };
}

const messages: Record<number, string> = {
    403: 'No tienes permiso para ver esta página.',
    404: 'Esta página no existe.',
    413: 'El fichero es demasiado grande.',
    419: 'La página ha caducado. Recárgala y vuelve a intentarlo.',
    429: 'Demasiadas peticiones. Espera un momento.',
    500: 'Algo ha fallado. Vuelve a intentarlo.',
    503: 'El servicio no está disponible ahora mismo.',
};

export default function Error({ error }: Props) {
    return (
        <>
            <div className="flex min-h-screen items-center justify-center bg-white px-6 text-[#1b1b18]">
                <main className="flex items-center gap-4 text-[#706f6c]">
                    <span className="border-r border-[#1b1b18]/10 pr-4 text-lg font-medium text-[#1b1b18]">
                        {error.status}
                    </span>
                    <p className="text-sm">{messages[error.status] ?? error.message}</p>
                </main>
            </div>
        </>
    );
}
