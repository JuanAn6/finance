import { AlertDialog } from '@base-ui/react/alert-dialog';
import { Form } from '@inertiajs/react';
import { useState } from 'react';
import Button, { buttonClass } from './Button';
import { backdrop, popup } from './dialog';

interface Props {
    name: string;
    action: string;
    label?: string;
    description?: string;
}

export default function DeleteDialog({ name, action, label = 'Borrar', description = 'No se puede deshacer.' }: Props) {
    const [open, setOpen] = useState(false);

    return (
        <AlertDialog.Root open={open} onOpenChange={setOpen}>
            <AlertDialog.Trigger className={buttonClass('ghost')} aria-label={`${label} ${name}`}>
                {label}
            </AlertDialog.Trigger>
            <AlertDialog.Portal>
                <AlertDialog.Backdrop className={backdrop} />
                <AlertDialog.Popup className={popup}>
                    <AlertDialog.Title className="text-lg font-semibold break-words">
                        ¿{label} «{name}»?
                    </AlertDialog.Title>
                    <AlertDialog.Description className="mt-2 text-sm text-slate-600">
                        {description}
                    </AlertDialog.Description>
                    <Form
                        action={action}
                        method="delete"
                        options={{ preserveScroll: true }}
                        onSuccess={() => setOpen(false)}
                        className="mt-6 flex justify-end gap-3"
                    >
                        {({ processing }) => (
                            <>
                                <AlertDialog.Close className={buttonClass('secondary')}>Cancelar</AlertDialog.Close>
                                <Button type="submit" variant="danger" disabled={processing}>
                                    {label}
                                </Button>
                            </>
                        )}
                    </Form>
                </AlertDialog.Popup>
            </AlertDialog.Portal>
        </AlertDialog.Root>
    );
}
