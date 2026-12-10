# Some `zsh` commands for backing up a Hugging Face repo (tweaked lightly from the procedure for [OpenUncensored⁄Qwen4-35B-A3B-Uncensored-GGUF꞉Q8_0](../04/OpenUncensored⁄Qwen4-35B-A3B-Uncensored-GGUF꞉Q8_0.md).

```zsh
. "$BLOG_ROOT/2026/10/22/slugify_path.zsh"
. "$BLOG_ROOT/2025/08/06/src/echodo.sh"

export HF_XET_RECONSTRUCT_WRITE_SEQUENTIALLY=1
export HF0="/mnt/h374/co/huggingface"

export X1="HauhauCS/Qwen3.8-27B-Uncensored-HauhauCS-Aggressive-MTP-GGUF"
export Q1="Q8_K_P"
export X2="$X1"

export X2="$X2:$Q1"

export X2=$(slugify_path "$X2")

echo "$HF0/$X2"

R1="$(blog)/${X2}.md" && echo "$R1"

echodo mkdir -p "$HF0/$X2"
echodo uv tool upgrade hf

echodo hf download --local-dir "$HF0/$X2" "hf://$X1" --include "*-$Q1*" --include "*mmproj-*" --include "*FastMTP*" --include "*README*" --include "*RELEASE*" --dry-run
echodo hf download --local-dir "$HF0/$X2" "hf://$X1" --include "*-$Q1*" --include "*mmproj-*" --include "*FastMTP*" --include "*README*" --include "*RELEASE*"

useborg "$(ls /mnt/h374/borg)"
export SLUG1="🤗⁄$X2★$(stardate)" && echo "$SLUG1"
cd "$HF0" && borg-backup.py --exact-name --no-excludes "$SLUG1" "$X2"
echodo hf cache verify --local-dir "$HF0/$X2" "$X1"
echodo borg list --short "::$SLUG1"

for f1 in "$HF0/$X2/"*-$Q1*; do echodo lms import --copy --user-repo "$X1" "$f1"; done
for f1 in "$HF0/$X2/"mmproj*; do echodo lms import --copy --user-repo "$X1" "$f1"; done
for f1 in "$HF0/$X2/"*FastMTP*.gguf; do echodo lms import --copy --user-repo "$X1" "$f1"; done

echodo rm -rf "$HF0/$X2"
```
