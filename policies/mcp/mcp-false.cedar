// Reusable preset. MCP gateway closed. Leave this file unchanged.
// Docker does not load this file. No permit: registration and tool use
// are denied.
// local-stdio runs on the host, outside the sandbox VM.
// Agents: do not add a permit to this preset. A course that names a
// server uses mcp-true.cedar instead.

forbid (principal, action == MCP::Action::"register", resource)
when { resource.type == "local-stdio" };
