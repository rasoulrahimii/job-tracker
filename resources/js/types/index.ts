export interface Category {
    id: number;
    name: string;
    color: string;
    description: string | null;
    position: number;
    job_applications_count?: number;
}

export interface TimelineEvent {
    id: number;
    job_application_id: number;
    kind: string;
    title: string | null;
    body: string | null;
    happened_on: string | null;
    created_at: string;
}

export interface Attachment {
    id: number;
    job_application_id: number;
    kind: string;
    name: string;
    /** In bytes. */
    size: number;
    created_at: string;
}

export interface Application {
    id: number;
    category_id: number | null;
    company_name: string;
    position: string;
    status: string;
    starred: boolean;
    location: string | null;
    work_mode: string | null;
    visa_sponsorship: string | null;
    salary: string | null;
    job_url: string | null;
    company_website: string | null;
    source: string | null;
    applied_on: string | null;
    follow_up_on: string | null;
    notes: string | null;
    cover_letter: string | null;
    job_description: string | null;
    created_at: string;
    updated_at: string;
    category?: Category | null;
    timeline_events?: TimelineEvent[];
    attachments?: Attachment[];
}

export interface ApplicationSummary {
    id: number;
    category_id: number | null;
    company_name: string;
    position: string;
    status: string;
    starred: boolean;
    location: string | null;
    work_mode: string | null;
    salary: string | null;
    job_url: string | null;
    applied_on: string | null;
    follow_up_on: string | null;
    interviews: number;
}

export interface Activity {
    id: number;
    kind: string;
    title: string | null;
    happened_on: string | null;
    application_id: number;
    company_name: string;
}

export interface Paginated<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
    prev_page_url: string | null;
    next_page_url: string | null;
}

export interface Filters {
    q: string | null;
    category: number | null;
    status: string | null;
    work_mode: string | null;
    starred: boolean | null;
    sort: string | null;
}

export interface SharedProps {
    name: string;
    today: string;
    auth: {
        enabled: boolean;
        username: string | null;
    };
    sidebar: {
        total: number;
        categories: Category[];
    } | null;
    status: string | null;
    /** Where the data lives: on the server running the tracker, or in this browser. */
    storage: 'server' | 'browser';
    [key: string]: unknown;
}
