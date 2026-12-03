#!/bin/bash
if [ -f post-commit.backend.fail.log ] || [ -f post-commit.frontend.fail.log ]; then
    cat post-commit.backend.fail.log || echo "backend checks OK"
    cat post-commit.frontend.fail.log || echo "frontend checks OK"
    rm post-commit.backend.fail.log || true
    rm post-commit.frontend.fail.log || true
    echo "Resetting to previous commit."
    echo "Saved git commit message:"
    git log --format='%h %B' -n 1
    git reset --soft HEAD^
fi

