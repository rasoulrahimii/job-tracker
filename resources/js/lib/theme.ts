import { useCallback, useEffect, useState } from 'react';

export type Theme = 'light' | 'dark' | 'system';

const STORAGE_KEY = 'theme';

function stored(): Theme {
    if (typeof localStorage === 'undefined') {
        return 'system';
    }

    const value = localStorage.getItem(STORAGE_KEY);

    return value === 'light' || value === 'dark' ? value : 'system';
}

function apply(theme: Theme): void {
    const dark = theme === 'dark' || (theme === 'system' && window.matchMedia('(prefers-color-scheme: dark)').matches);

    document.documentElement.classList.toggle('dark', dark);
}

export function useTheme(): [Theme, (theme: Theme) => void] {
    const [theme, setThemeState] = useState<Theme>('system');

    useEffect(() => {
        setThemeState(stored());

        const media = window.matchMedia('(prefers-color-scheme: dark)');
        const onChange = () => apply(stored());

        media.addEventListener('change', onChange);

        return () => media.removeEventListener('change', onChange);
    }, []);

    const setTheme = useCallback((next: Theme) => {
        if (next === 'system') {
            localStorage.removeItem(STORAGE_KEY);
        } else {
            localStorage.setItem(STORAGE_KEY, next);
        }

        setThemeState(next);
        apply(next);
    }, []);

    return [theme, setTheme];
}
