// Local overlay. Gitignored. Name this course's server here.
// Leave mcp-false.cedar and mcp-true.cedar unchanged.
// mcp: true does not open the gateway. There is no permit in this file.
// Do not add: permit (principal, action, resource);
//
// A server this course names needs a permit for register that matches
// both the registered name and identityURL, and a permit for invokeTool
// with resource.readOnly == true.
// A direct connection from inside the VM is outbound traffic. Block that
// host in the network policy too.
// A server that is already registered also needs a use-time forbid for
// every name it was registered under.
//
// local-stdio runs on the host, outside the sandbox VM.

forbid (principal, action == MCP::Action::"register", resource)
when { resource.type == "local-stdio" };
