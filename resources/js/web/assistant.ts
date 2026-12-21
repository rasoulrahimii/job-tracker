/**
 * Lets an AI assistant working in this browser use the tracker directly instead of clicking through it.
 *
 * The tools are the ones the server version offers over MCP. They are reachable two ways:
 *
 * - `window.jobTracker`, for an assistant that can run JavaScript in the page:
 *   `await jobTracker.call('search_applications', { query: 'acme' })`. `jobTracker.tools` lists them.
 * - WebMCP, where the browser has it: each tool is registered with the page's model context, so an assistant
 *   built into the browser finds them by itself. The API is still an experiment in browsers, hence the care.
 *
 * Everything still happens in this tab: a tool reads and writes the same browser storage the pages do.
 */

import type { ToolDefinition } from './backend';
import { describeTools, tool } from './backend';

type ToolResult = { ok: true; result: unknown } | { ok: false; error: string };

interface JobTracker {
    instructions: string;
    tools: ToolDefinition[];
    call: (name: string, args?: Record<string, unknown>) => Promise<ToolResult>;
}

interface ModelContext {
    registerTool?: (tool: {
        name: string;
        description: string;
        inputSchema: Record<string, unknown>;
        execute: (args: Record<string, unknown>) => Promise<unknown>;
    }) => unknown;
}

declare global {
    interface Window {
        jobTracker?: JobTracker;
    }
}

export function expose(onChange: () => void): void {
    const { instructions, tools } = describeTools();

    async function call(name: string, args: Record<string, unknown> = {}): Promise<ToolResult> {
        const answer = await tool(name, args);

        if (answer.changed) {
            onChange();
        }

        return answer.ok ? { ok: true, result: answer.result } : { ok: false, error: String(answer.result) };
    }

    window.jobTracker = { instructions, tools, call };

    register(tools, call);
}

function register(tools: ToolDefinition[], call: JobTracker['call']): void {
    const context =
        (document as { modelContext?: ModelContext }).modelContext ??
        (navigator as { modelContext?: ModelContext }).modelContext;

    if (typeof context?.registerTool !== 'function') {
        return;
    }

    for (const definition of tools) {
        try {
            context.registerTool({
                name: definition.name,
                description: definition.description,
                inputSchema: definition.inputSchema,
                execute: async (args) => {
                    const answer = await call(definition.name, args);

                    return {
                        content: [{ type: 'text', text: JSON.stringify(answer.ok ? answer.result : answer.error) }],
                        isError: !answer.ok,
                    };
                },
            });
        } catch {
            // A browser with a different draft of the API: the page still works, and so does `window.jobTracker`...
        }
    }
}
