# saga CLI

`saga` is the command-line client for Saga. Use it to manage your repositories and the workspaces where your agents run.

## Commands

| Command             | Description                                                        |
| ------------------- | ------------------------------------------------------------------ |
| `saga auth login`   | Sign in and get a CLI token.                                       |
| `saga auth logout`  | Delete the stored credentials.                                     |
| `saga auth refresh` | Refresh the CLI token.                                             |
| `saga auth status`  | Show the signed-in account and the authentication status.          |
| `saga repo clone`   | Clone a repository.                                                |
| `saga repo create`  | Create a repository.                                               |
| `saga repo delete`  | Delete a repository.                                               |
| `saga repo list`    | List your repositories and the repositories of your organizations. |

## Authentication

### `saga auth login`

```sh
saga auth login
```

Opens the Saga website in your browser so you can sign in. If you are already signed in, the command returns a token that the CLI uses for later commands.

### `saga auth logout`

```sh
saga auth logout
```

Deletes the stored credentials.

### `saga auth refresh`

```sh
saga auth refresh
```

Replaces the current token with a new one.

### `saga auth status`

```sh
saga auth status
```

Prints the signed-in account and the authentication status.

## Repositories

Commands that take a repository accept `owner/repo`. For a repository you own, `owner` is your username. For an organization repository, `owner` is the organization name.

### `saga repo clone`

```sh
saga repo clone <owner/repo>
```

Clones the repository `repo` that belongs to `owner`.

Example:

```sh
saga repo clone my-org/ghostty
```

### `saga repo create`

```sh
saga repo create [<org>/]<name> [flags]
```

Creates a repository. Without arguments, the command asks for each value interactively. You must pass either `--public` or `--private`. The command has no default visibility.

To create the repository in one of your organizations, put the organization name before the repository name:

```sh
saga repo create my-org/ghostty
```

| Flag              | Default | Description                                                |
| ----------------- | ------- | ---------------------------------------------------------- |
| `--public`        |         | Make the repository public. Pass this flag or `--private`. |
| `--private`       |         | Make the repository private. Pass this flag or `--public`. |
| `--source <path>` | `.`     | Directory to create the repository from.                   |

### `saga repo delete`

```sh
saga repo delete [<org>/]<name>
```

Deletes a repository. For a repository you own, pass the name only. For an organization repository, put the organization name first.

Examples:

```sh
saga repo delete ghostty
saga repo delete my-org/ghostty
```

### `saga repo list`

```sh
saga repo list
```

Lists the repositories you own and the repositories of every organization you belong to.
