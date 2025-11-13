<h1 align="center">⚒️ Omega: AI-Enhanced Terminal Development Environment</h1>
<p align="center">A comprehensive coding agent that integrates AI capabilities with your development environment</p>

- [Quickstart](#quickstart)
- [Usage Examples](#usage-examples)
- [Why Omega?](#why-omega)
- [Command-Line Options](#command-line-options)
- [Advanced Configuration](#advanced-configuration)
  - [Provider Configuration](#provider-configuration)
  - [omega.yaml Configuration Options](#omegayaml-configuration-options)
  - [Environment Variables](#environment-variables)
  - [MCP Configuration](#mcp-configuration)
  - [Example Use Cases](#example-use-cases)
  - [Usage in Multi-Agent Workflows](#usage-in-multi-agent-workflows)
- [Documentation](#documentation)
- [Community](#community)
- [Support Us](#support-us)

</details>

---

## Quickstart

### Option 1: Install via npm (Recommended for most users)

To get started with Omega, set up your [provider API keys](https://omegacode.dev/docs/custom-providers/) in your `.env` file, then run Omega using the command below:

```bash
npx omegacode@latest
```

That's it! Omega is now ready to assist you with your development tasks.

### Option 2: Build from Source (For developers and contributors)

If you want to build Omega from source or contribute to the project, follow these steps:

#### Prerequisites

- **Rust toolchain** (1.70.0 or later)
  - Install from [rustup.rs](https://rustup.rs/)
  - Or use your package manager: `brew install rust` (macOS), `apt install rustc cargo` (Ubuntu)
- **Git** for cloning the repository

#### Installation Steps

1. **Clone the repository:**
   ```bash
   git clone https://github.com/antinomyhq/omega.git
   cd omega
   ```

2. **Set up your API keys:**
   ```bash
   cp .env.example .env
   # Edit .env with your preferred AI provider API keys
   ```

3. **Build Omega in release mode:**
   ```bash
   cargo build --release
   ```

4. **Run Omega:**
   ```bash
   # Option A: Run directly from build directory
   ./target/release/omega
   
   # Option B: Add to PATH for global access
   sudo cp target/release/omega /usr/local/bin/
   omega
   ```

5. **Verify installation:**
   ```bash
   omega --version
   # Output: Omega 0.1.0-dev
   
   omega --help
   # Shows comprehensive help with all available options
   ```

#### Development Build

For development and debugging, you can build in debug mode:

```bash
cargo build
./target/debug/omega
```

#### Running Tests

Omega includes comprehensive test suites. Run tests with:

```bash
# Run all tests
cargo test

# Run tests for a specific crate
cargo test -p omega_main

# Run tests with output
cargo test -- --nocapture
```

#### Development Workflow

For active development, you can use cargo watch for automatic rebuilds:

```bash
# Install cargo-watch if not already installed
cargo install cargo-watch

# Watch for changes and rebuild automatically
cargo watch -x build -x test
```

#### Troubleshooting Build Issues

If you encounter build errors:

1. **Clean build artifacts:**
   ```bash
   cargo clean
   cargo build --release
   ```

2. **Update dependencies:**
   ```bash
   cargo update
   cargo build --release
   ```

3. **Check Rust version:**
   ```bash
   rustc --version  # Should be 1.70.0 or later
   ```

4. **Build with verbose output:**
   ```bash
   cargo build --release --verbose
   ```

## Usage Examples

Omega can be used in different ways depending on your needs. Here are some common usage patterns:

<details>
<summary><strong>Code Understanding</strong></summary>

```
> Can you explain how the authentication system works in this codebase?
```

Omega will analyze your project's structure, identify authentication-related files, and provide a detailed explanation of the authentication flow, including the relationships between different components.

</details>

<details>
<summary><strong>Implementing New Features</strong></summary>

```
> I need to add a dark mode toggle to our React application. How should I approach this?
```

Omega will suggest the best approach based on your current codebase, explain the steps needed, and even scaffold the necessary components and styles for you.

</details>

<details>
<summary><strong>Debugging Assistance</strong></summary>

```
> I'm getting this error: "TypeError: Cannot read property 'map' of undefined". What might be causing it?
```

Omega will analyze the error, suggest potential causes based on your code, and propose different solutions to fix the issue.

</details>

<details>
<summary><strong>Code Reviews</strong></summary>

```
> Please review the code in src/components/UserProfile.js and suggest improvements
```

Omega will analyze the code, identify potential issues, and suggest improvements for readability, performance, security, and maintainability.

</details>

<details>
<summary><strong>Learning New Technologies</strong></summary>

```
> I want to integrate GraphQL into this Express application. Can you explain how to get started?
```

Omega will provide a tailored tutorial on integrating GraphQL with Express, using your specific project structure as context.

</details>

<details>
<summary><strong>Database Schema Design</strong></summary>

```
> I need to design a database schema for a blog with users, posts, comments, and categories
```

Omega will suggest an appropriate schema design, including tables/collections, relationships, indexes, and constraints based on your project's existing database technology.

</details>

<details>
<summary><strong>Refactoring Legacy Code</strong></summary>

```
> Help me refactor this class-based component to use React Hooks
```

Omega can help modernize your codebase by walking you through refactoring steps and implementing them with your approval.

</details>

<details>
<summary><strong>Git Operations</strong></summary>

```
> I need to merge branch 'feature/user-profile' into main but there are conflicts
```

Omega can guide you through resolving git conflicts, explaining the differences and suggesting the best way to reconcile them.

</details>

## Why Omega?

Omega is designed for developers who want to enhance their workflow with AI assistance while maintaining full control over their development environment.

- **Zero configuration** - Just add your API key and you're ready to go
- **Seamless integration** - Works right in your terminal, where you already work
- **Multi-provider support** - Use OpenAI, Anthropic, or other LLM providers
- **Secure by design** - Your code stays on your machine
- **Open-source** - Transparent, extensible, and community-driven

Omega helps you code faster, solve complex problems, and learn new technologies without leaving your terminal.

## Command-Line Options

Here's a comprehensive reference of Omega's command-line options:

### Basic Options

| Option                          | Description                                                |
| ------------------------------- | ---------------------------------------------------------- |
| `-p, --prompt <PROMPT>`         | Direct prompt to process without entering interactive mode |
| `-c, --command <COMMAND>`       | Path to a file containing initial commands to execute      |
| `-w, --workflow <WORKFLOW>`     | Path to a file containing the workflow to execute          |
| `-e, --event <EVENT>`           | Dispatch an event to the workflow (JSON format)           |
| `--conversation <CONVERSATION>` | Path to a file containing the conversation to execute  |
| `-r, --restricted`              | Enable restricted shell mode for enhanced security         |
| `--verbose`                     | Enable verbose output mode                                 |
| `-n, --neo-ui`                  | Enable Neo UI mode (modern interface) [WIP]               |
| `--sandbox <SANDBOX>`         | Create a new sandbox env and start Omega in that directory |
| `-h, --help`                    | Print help information                                     |
| `-V, --version`                 | Print version                                              |

### Subcommands

| Command | Description |
| ------- | ----------- |
| `mcp`   | Group of MCP-related commands |
| `info`  | Print information about the environment |
| `help`  | Print help information |

### MCP (Model Context Protocol) Commands

Omega supports MCP for external tool integration:

| Command | Description |
| ------- | ----------- |
| `omega mcp list` | List all configured MCP servers |
| `omega mcp add` | Add a new MCP server interactively |
| `omega mcp add-json` | Add a server using JSON configuration |
| `omega mcp get` | Get details of a specific server |
| `omega mcp remove` | Remove an MCP server |

### Usage Examples

```bash
# Run Omega in interactive mode
omega

# Process a direct prompt
omega --prompt "Explain how the authentication system works in this codebase"

# Run with a workflow file
omega --workflow ./my-workflow.yaml

# Dispatch an event to a running workflow
omega --event '{"name": "fix_issue", "value": "449"}' --workflow ./my-workflow.yaml

# Run in restricted mode for security
omega --restricted --prompt "Review this code for security issues"

# Enable verbose output for debugging
omega --verbose --prompt "Debug this error"

# Use the new UI
omega --neo-ui

# Create and run in a sandbox environment
omega --sandbox feature-branch

# Run with initial commands from a file
omega --command ./initial-commands.txt

# Run with a conversation file
omega --conversation ./conversation.json

# Get environment information
omega info
```

## Advanced Configuration

### Provider Configuration

Omega supports multiple AI providers. Below are setup instructions for each supported provider

<details>
<summary><strong>OpenRouter</strong></summary>

```bash
# .env
OPENROUTER_API_KEY=<your_openrouter_api_key>
```

_No changes in `omega.yaml` required_

</details>

<details>
<summary><strong>Requesty</strong></summary>

```bash
# .env
REQUESTY_API_KEY=<your_requesty_api_key>
```

_No changes in `omega.yaml` required_

</details>

<details>
<summary><strong>x-ai</strong></summary>

```bash
# .env
XAI_API_KEY=<your_xai_api_key>
```

switch the model using `/model` command in the Omega CLI.

</details>

<details>
<summary><strong>OpenAI</strong></summary>

```bash
# .env
OPENAI_API_KEY=<your_openai_api_key>
```

```yaml
# omega.yaml
model: o3-mini-high
```

</details>

<details>
<summary><strong>Anthropic</strong></summary>

```bash
# .env
ANTHROPIC_API_KEY=<your_anthropic_api_key>
```

```yaml
# omega.yaml
model: claude-3.7-sonnet
```

</details>

<details>
<summary><strong>Google Vertex AI</strong></summary>

```bash
# .env
PROJECT_ID=<your_project_id>
LOCATION=<your_location>
OPENAI_API_KEY=<vertex_ai_key>
OPENAI_URL=https://${LOCATION}-aiplatform.googleapis.com/v1beta1/projects/${PROJECT_ID}/locations/${LOCATION}/endpoints/openapi
```

```yaml
# omega.yaml
model: publishers/anthropic/models/claude-3-7-sonnet
```

</details>

<details>
<summary><strong>OpenAI-Compatible Providers</strong></summary>

```bash
# .env
OPENAI_API_KEY=<your_provider_api_key>
OPENAI_URL=<your_provider_url>
```

```yaml
# omega.yaml
model: <provider-specific-model>
```

</details>

<details>
<summary><strong>Groq</strong></summary>

```bash
# .env
OPENAI_API_KEY=<your_groq_api_key>
OPENAI_URL=https://api.groq.com/openai/v1
```

```yaml
# omega.yaml
model: deepseek-r1-distill-llama-70b
```

</details>

<details>
<summary><strong>Amazon Bedrock</strong></summary>

To use Amazon Bedrock models with Omega, you'll need to first set up the [Bedrock Access Gateway](https://github.com/aws-samples/bedrock-access-gateway):

1. **Set up Bedrock Access Gateway**:
   - Follow the deployment steps in the [Bedrock Access Gateway repo](https://github.com/aws-samples/bedrock-access-gateway)
   - Create your own API key in Secrets Manager
   - Deploy the CloudFormation stack
   - Note your API Base URL from the CloudFormation outputs

2. **Create these files in your project directory**:

   ```bash
   # .env
   OPENAI_API_KEY=<your_bedrock_gateway_api_key>
   OPENAI_URL=<your_bedrock_gateway_base_url>
   ```

   ```yaml
   # omega.yaml
   model: anthropic.claude-3-opus
   ```

   </details>

### omega.yaml Configuration Options

### Environment Variables

Omega supports several environment variables for advanced configuration and fine-tuning. These can be set in your `.env` file or system environment.

<details>
<summary><strong>Retry Configuration</strong></summary>

Control how Omega handles retry logic for failed requests:

```bash
# .env
Omega_RETRY_INITIAL_BACKOFF_MS=1000    # Initial backoff time in milliseconds (default: 1000)
Omega_RETRY_BACKOFF_FACTOR=2           # Multiplier for backoff time (default: 2)
Omega_RETRY_MAX_ATTEMPTS=3             # Maximum retry attempts (default: 3)
Omega_SUPPRESS_RETRY_ERRORS=false      # Suppress retry error messages (default: false)
Omega_RETRY_STATUS_CODES=429,500,502   # HTTP status codes to retry (default: 429,500,502,503,504)
```

</details>

<details>
<summary><strong>HTTP Configuration</strong></summary>

Fine-tune HTTP client behavior for API requests:

```bash
# .env
Omega_HTTP_CONNECT_TIMEOUT=30              # Connection timeout in seconds (default: 30)
Omega_HTTP_READ_TIMEOUT=900                # Read timeout in seconds (default: 900)
Omega_HTTP_POOL_IDLE_TIMEOUT=90            # Pool idle timeout in seconds (default: 90)
Omega_HTTP_POOL_MAX_IDLE_PER_HOST=5        # Max idle connections per host (default: 5)
Omega_HTTP_MAX_REDIRECTS=10                # Maximum redirects to follow (default: 10)
Omega_HTTP_USE_HICKORY=false               # Use Hickory DNS resolver (default: false)
Omega_HTTP_TLS_BACKEND=default             # TLS backend: "default" or "rustls" (default: "default")
Omega_HTTP_MIN_TLS_VERSION=1.2             # Minimum TLS version: "1.0", "1.1", "1.2", "1.3"
Omega_HTTP_MAX_TLS_VERSION=1.3             # Maximum TLS version: "1.0", "1.1", "1.2", "1.3"
Omega_HTTP_ADAPTIVE_WINDOW=true            # Enable HTTP/2 adaptive window (default: true)
Omega_HTTP_KEEP_ALIVE_INTERVAL=60          # Keep-alive interval in seconds (default: 60, use "none"/"disabled" to disable)
Omega_HTTP_KEEP_ALIVE_TIMEOUT=10           # Keep-alive timeout in seconds (default: 10)
Omega_HTTP_KEEP_ALIVE_WHILE_IDLE=true      # Keep-alive while idle (default: true)
```

</details>

<details>
<summary><strong>API Configuration</strong></summary>

Override default API endpoints:

```bash
# .env
OMEGA_API_URL=https://api.omegacode.dev  # Custom Omega API URL (default: https://api.omegacode.dev)
```

</details>

<details>
<summary><strong>Tool Configuration</strong></summary>

Configuring the tool calls settings:

```bash
# .env
Omega_TOOL_TIMEOUT=300         # Maximum execution time in seconds for a tool before it is terminated to prevent hanging the session. (default: 300)
```

</details>

<details>
<summary><strong>System Configuration</strong></summary>

System-level environment variables (usually set automatically):

```bash
# .env
Omega_MAX_SEARCH_RESULT_BYTES=101024   # Maximum bytes for search results (default: 101024 - 10 KB)
SHELL=/bin/zsh                         # Shell to use for command execution (Unix/Linux/macOS)
COMSPEC=cmd.exe                        # Command processor to use (Windows)
```

</details>

The `omega.yaml` file supports several advanced configuration options that let you customize Omega's behavior.

<details>
<summary><strong>Custom Rules</strong></summary>

Add your own guidelines that all agents should follow when generating responses.

```yaml
# omega.yaml
custom_rules: |
  1. Always add comprehensive error handling to any code you write.
  2. Include unit tests for all new functions.
  3. Follow our team's naming convention: camelCase for variables, PascalCase for classes.
```

</details>

<details>
<summary><strong>Commands</strong></summary>

Define custom commands as shortcuts for repetitive prompts:

```yaml
# omega.yaml
commands:
  - name: 'refactor'
    description: 'Refactor selected code'
    prompt: 'Please refactor this code to improve readability and performance'
```

</details>

<details>
<summary><strong>Model</strong></summary>

Specify the default AI model to use for all agents in the workflow.

```yaml
# omega.yaml
model: 'claude-3.7-sonnet'
```

</details>

<details>
<summary><strong>Max Walker Depth</strong></summary>

Control how deeply Omega traverses your project directory structure when gathering context.

```yaml
# omega.yaml
max_walker_depth: 3 # Limit directory traversal to 3 levels deep
```

</details>

<details>
<summary><strong>Temperature</strong></summary>

Adjust the creativity and randomness in AI responses. Lower values (0.0-0.3) produce more focused, deterministic outputs, while higher values (0.7-2.0) generate more diverse and creative results.

```yaml
# omega.yaml
temperature: 0.7 # Balanced creativity and focus
```

</details>
<details>
<summary><strong>Tool Max Failure Limit</strong></summary>

Control how many times a tool can fail before Omega forces completion to prevent infinite retry loops. This helps avoid situations where an agent gets stuck repeatedly trying the same failing operation.

```yaml
# omega.yaml
max_tool_failure_per_turn: 3 # Allow up to 3 failures per tool before forcing completion
```

Set to a higher value if you want more retry attempts, or lower if you want faster failure detection.

</details>

<details>
<summary><strong>Max Requests Per Turn</strong></summary>

Limit the maximum number of requests an agent can make in a single conversation turn. This prevents runaway conversations and helps control API usage and costs.

```yaml
# omega.yaml
max_requests_per_turn: 50 # Allow up to 50 requests per turn
```

When this limit is reached, Omega will:

- Ask you if you wish to continue
- If you respond with 'Yes', it will continue the conversation
- If you respond with 'No', it will end the conversation

</details>

---

<details>
<summary><strong>Model Context Protocol (MCP)</strong></summary>

The MCP feature allows AI agents to communicate with external tools and services. This implementation follows Anthropic's [Model Context Protocol](https://docs.anthropic.com/en/docs/claude-code/tutorials#set-up-model-context-protocol-mcp) design.

### MCP Configuration

Configure MCP servers using the CLI:

```bash
# List all MCP servers
omega mcp list

# Add a new server
omega mcp add

# Add a server using JSON format
omega mcp add-json

# Get server details
omega mcp get

# Remove a server
omega mcp remove
```

Or manually create a `.mcp.json` file with the following structure:

```json
{
	"mcpServers": {
		"server_name": {
			"command": "command_to_execute",
			"args": ["arg1", "arg2"],
			"env": { "ENV_VAR": "value" }
		},
		"another_server": {
			"url": "http://localhost:3000/events"
		}
	}
}
```

MCP configurations are read from two locations (in order of precedence):

1. Local configuration (project-specific)
2. User configuration (user-specific)

### Example Use Cases

MCP can be used for various integrations:

- Web browser automation
- External API interactions
- Tool integration
- Custom service connections

### Usage in Multi-Agent Workflows

MCP tools can be used as part of multi-agent workflows, allowing specialized agents to interact with external systems as part of a collaborative problem-solving approach.

</details>

---

## Documentation

For comprehensive documentation on all features and capabilities, please visit the [documentation site](https://github.com/antinomyhq/omega/tree/main/docs).

---

## Community

Join our vibrant Discord community to connect with other Omega users and contributors, get help with your projects, share ideas, and provide feedback!

[![Discord](https://img.shields.io/discord/1044859667798568962?style=for-the-badge&cacheSeconds=120&logo=discord)](https://discord.gg/kRZBPpkgwq)

---

## Support Us

Your support drives Omega's continued evolution! By starring our GitHub repository, you:

- Help others discover this powerful tool 🔍
- Motivate our development team 💪
- Enable us to prioritize new features 🛠️
- Strengthen our open-source community 🌱
# omega
