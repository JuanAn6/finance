import { Dialog } from '@base-ui/react/dialog';
import { Form } from '@inertiajs/react';
import { useState, type ReactNode } from 'react';
import Button, { buttonClass } from './Button';
import { backdrop, popup } from './dialog';

interface Props {
    trigger: string;
    triggerLabel?: string;
    triggerVariant?: 'primary' | 'ghost';
    title: string;
    action: string;
    method: 'post' | 'put';
    children: (errors: Record<string, string>) => ReactNode;
}

export default function FormDialog({ trigger, triggerLabel, triggerVariant, title, action, method, children }: Props) {
    const [open, setOpen] = useState(false);

    return (
        <Dialog.Root open={open} onOpenChange={setOpen}>
            <Dialog.Trigger className={buttonClass(triggerVariant)} aria-label={triggerLabel}>
                {trigger}
            </Dialog.Trigger>
            <Dialog.Portal>
                <Dialog.Backdrop className={backdrop} />
                <Dialog.Popup className={popup}>
                    <Dialog.Title className="text-lg font-semibold">{title}</Dialog.Title>
                    <Form
                        action={action}
                        method={method}
                        options={{ preserveScroll: true }}
                        onSuccess={() => setOpen(false)}
                        className="mt-5 flex flex-col gap-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                {children(errors)}
                                <div className="mt-2 flex justify-end gap-3">
                                    <Dialog.Close className={buttonClass('secondary')}>Cancelar</Dialog.Close>
                                    <Button type="submit" disabled={processing}>
                                        Guardar
                                    </Button>
                                </div>
                            </>
                        )}
                    </Form>
                </Dialog.Popup>
            </Dialog.Portal>
        </Dialog.Root>
    );
}
