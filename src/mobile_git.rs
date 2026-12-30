//! Git operations for the mobile client. Divergent changes are merged in memory
//! before updating the working tree, so conflicts leave local notes intact.
use git2::{
    build::RepoBuilder, AutotagOption, Cred, Error, FetchOptions, MergeOptions, Oid, PushOptions,
    RemoteCallbacks, Repository, Signature,
};
use std::path::Path;

fn callbacks(token: &str) -> RemoteCallbacks<'_> {
    let mut cb = RemoteCallbacks::new();
    if !token.is_empty() {
        cb.credentials(move |_, _, _| Cred::userpass_plaintext("x-access-token", token));
    }
    cb
}

fn checkout_head(repo: &Repository, oid: Oid) -> Result<(), Error> {
    let object = repo.find_object(oid, None)?;
    repo.checkout_tree(&object, None)?;
    let head = repo.head()?;
    let name = head
        .name()
        .ok_or_else(|| Error::from_str("Invalid branch name"))?
        .to_owned();
    repo.find_reference(&name)?.set_target(oid, "Luma sync")?;
    Ok(())
}

pub fn sync(path: &Path, url: &str, token: &str) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("Use an HTTPS repository URL.".to_owned());
    }
    sync_inner(path, url, token).map_err(|e| e.message().to_owned())
}

fn sync_inner(path: &Path, url: &str, token: &str) -> Result<(), Error> {
    if !path.join(".git").exists() {
        if std::fs::read_dir(path)
            .map_err(|e| Error::from_str(&e.to_string()))?
            .next()
            .is_some()
        {
            return Err(Error::from_str(
                "The local folder must be empty before connecting an existing repository.",
            ));
        }
        let mut fetch = FetchOptions::new();
        fetch.remote_callbacks(callbacks(token));
        let mut builder = RepoBuilder::new();
        builder.fetch_options(fetch);
        builder
            .clone(url, path)
            .map_err(|e| Error::from_str(&format!("Clone failed: {}", e.message())))?;
        return Ok(());
    }

    let repo = Repository::open(path)?;
    let remote_url = repo.find_remote("origin")?.url().unwrap_or("").to_owned();
    if remote_url.trim_end_matches('/').trim_end_matches(".git")
        != url.trim_end_matches('/').trim_end_matches(".git")
    {
        return Err(Error::from_str(
            "This folder is connected to a different repository.",
        ));
    }
    if repo.state() != git2::RepositoryState::Clean {
        return Err(Error::from_str(
            "The repository has an unfinished operation. Resolve it on desktop first.",
        ));
    }
    let sig = Signature::now("Luma", "luma@localhost")?;
    let mut index = repo.index()?;
    index.add_all(["*"].iter(), git2::IndexAddOption::DEFAULT, None)?;
    index.update_all(["*"].iter(), None)?;
    index.write()?;
    let tree_id = index.write_tree()?;
    let tree = repo.find_tree(tree_id)?;
    let head = repo.head()?.peel_to_commit()?;
    if head.tree_id() != tree_id {
        repo.commit(
            Some("HEAD"),
            &sig,
            &sig,
            "Sync notes from iOS",
            &tree,
            &[&head],
        )?;
    }
    let local = repo.head()?.peel_to_commit()?;
    let branch = repo
        .head()?
        .shorthand()
        .ok_or_else(|| Error::from_str("No current branch"))?
        .to_owned();
    let mut remote = repo.find_remote("origin")?;
    let mut fetch = FetchOptions::new();
    fetch
        .remote_callbacks(callbacks(token))
        .download_tags(AutotagOption::None);
    let refspec = format!("refs/heads/{branch}:refs/remotes/origin/{branch}");
    remote
        .fetch(&[&refspec], Some(&mut fetch), None)
        .map_err(|e| Error::from_str(&format!("Fetch failed: {}", e.message())))?;
    let remote_ref = repo.find_reference(&format!("refs/remotes/origin/{branch}"))?;
    let upstream = remote_ref.peel_to_commit()?;
    let (ahead, behind) = repo.graph_ahead_behind(local.id(), upstream.id())?;
    if behind > 0 && ahead == 0 {
        checkout_head(&repo, upstream.id())?;
    } else if behind > 0 && ahead > 0 {
        let mut opts = MergeOptions::new();
        let mut merged = repo.merge_commits(&local, &upstream, Some(&mut opts))?;
        if merged.has_conflicts() {
            return Err(Error::from_str("Sync conflict. Local changes are preserved. Resolve the divergent branches on desktop."));
        }
        let merged_tree = repo.find_tree(merged.write_tree_to(&repo)?)?;
        let merge_id = repo.commit(
            None,
            &sig,
            &sig,
            "Merge notes from remote",
            &merged_tree,
            &[&local, &upstream],
        )?;
        checkout_head(&repo, merge_id)?;
    }
    let mut push = PushOptions::new();
    push.remote_callbacks(callbacks(token));
    // Capture server-side rejection messages even when the transport succeeds.
    let rejected = std::sync::Arc::new(std::sync::Mutex::new(None::<String>));
    let result = rejected.clone();
    let mut cb = callbacks(token);
    cb.push_update_reference(move |_, status| {
        if let Some(message) = status {
            *result.lock().unwrap() = Some(message.to_owned());
        }
        Ok(())
    });
    push.remote_callbacks(cb);
    let pushspec = format!("refs/heads/{branch}:refs/heads/{branch}");
    remote
        .push(&[&pushspec], Some(&mut push))
        .map_err(|e| Error::from_str(&format!("Push failed: {}", e.message())))?;
    let message = rejected.lock().unwrap().take();
    if let Some(message) = message {
        return Err(Error::from_str(&message));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn clones_and_exchanges_changes() {
        let root = std::env::temp_dir().join(format!("luma-sync-test-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let bare = root.join("remote.git");
        let remote = Repository::init_bare(&bare).unwrap();
        let sig = Signature::now("Test", "test@example.com").unwrap();
        let blob = remote.blob(b"# First").unwrap();
        let mut builder = remote.treebuilder(None).unwrap();
        builder.insert("First.md", blob, 0o100644).unwrap();
        let tree = remote.find_tree(builder.write().unwrap()).unwrap();
        remote
            .commit(Some("refs/heads/main"), &sig, &sig, "Initial", &tree, &[])
            .unwrap();
        remote.set_head("refs/heads/main").unwrap();
        drop(tree);
        drop(builder);
        let url = bare.to_str().unwrap();
        let a = root.join("a");
        let b = root.join("b");
        fs::create_dir(&a).unwrap();
        fs::create_dir(&b).unwrap();
        sync_inner(&a, url, "").unwrap();
        sync_inner(&b, url, "").unwrap();
        fs::write(a.join("A.md"), "from A").unwrap();
        sync_inner(&a, url, "").unwrap();
        fs::write(b.join("B.md"), "from B").unwrap();
        sync_inner(&b, url, "").unwrap();
        sync_inner(&a, url, "").unwrap();
        assert_eq!(fs::read_to_string(a.join("B.md")).unwrap(), "from B");
        assert_eq!(fs::read_to_string(b.join("A.md")).unwrap(), "from A");
        drop(remote);
        fs::remove_dir_all(root).unwrap();
    }
}
