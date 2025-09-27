# Project Description

**Deployed Frontend URL:** https://jagongan.yanu.my.id/

**Solana Program ID:** 47ofz98ZHkDxec7pBjBqPwq2VqhpK4h1BDhLa8h7zZWb

## Project Overview

### Description

Jagongan is a decentralized Twitter-like social dApp built on Solana. Users can post tweets, react (like/dislike), comment, and tip other users' tweets. All data is stored on-chain, and the program leverages PDAs for deterministic account management. The frontend is built with Next.js and integrates with Solana wallets for seamless user experience.

### Key Features

- **Post Tweets:** Users can create tweets with a topic and content (with length limits enforced on-chain).
- **React to Tweets:** Like or dislike any tweet. Each user can only react once per tweet.
- **Comment on Tweets:** Add comments to any tweet, with length limits enforced.
- **Remove Reactions/Comments:** Users can remove their own reactions or comments.
- **Tip Tweets:** Send SOL tips to tweet authors, with on-chain accounting of total tips per tweet.
- **View Timeline:** See all tweets, sorted by timestamp, with live updates.

### How to Use the dApp

1. **Connect Wallet:** Connect your Solana wallet using the wallet adapter.
2. **Post a Tweet:** Enter a topic and content, then submit to post a new tweet on-chain.
3. **React:** Like or dislike tweets. You can only react once per tweet, but can remove and re-add reactions.
4. **Comment:** Add comments to tweets. You can also remove your own comments.
5. **Tip:** Send SOL tips to tweet authors directly from the UI.
6. **Browse:** View all tweets, reactions, comments, and tip stats in the timeline.

## Program Architecture

The Jagongan Solana program is written in Rust using the Anchor framework. It defines three main account types (Tweet, Reaction, Comment) and exposes instructions for all user actions. All accounts are managed using PDAs to ensure uniqueness and security.

### PDA Usage

PDAs (Program Derived Addresses) are used to ensure deterministic and unique account addresses for tweets, reactions, and comments:

**PDAs Used:**

- **Tweet PDA:** `[topic, "TWEET_SEED", tweet_author]` — uniquely identifies a tweet by topic and author.
- **Reaction PDA:** `["TWEET_REACTION_SEED", reaction_author, tweet]` — uniquely identifies a user's reaction to a tweet.
- **Comment PDA:** `["COMMENT_SEED", comment_author, sha256(comment_content), tweet]` — uniquely identifies a comment by author, content, and tweet.

### Program Instructions

**Instructions Implemented:**

- **initialize:** Create a new tweet with topic and content.
- **likeTweet:** Add a like reaction to a tweet.
- **dislikeTweet:** Add a dislike reaction to a tweet.
- **reactionRemove:** Remove a user's reaction from a tweet.
- **commentTweet:** Add a comment to a tweet.
- **commentRemove:** Remove a user's comment from a tweet.
- **tipTweet:** Send a SOL tip to a tweet author and update the tweet's total tips.

### Account Structure

```rust
#[account]
pub struct Tweet {
    pub tweet_author: Pubkey,
    pub topic: String,      // max 32 bytes
    pub content: String,    // max 500 bytes
    pub timestamp: i64,
    pub likes: u64,
    pub dislikes: u64,
    pub total_tips: u64,
    pub bump: u8,
}

#[account]
pub struct Reaction {
    pub reaction_author: Pubkey,
    pub parent_tweet: Pubkey,
    pub reaction: ReactionType, // Like or Dislike
    pub bump: u8,
}

#[account]
pub struct Comment {
    pub comment_author: Pubkey,
    pub parent_tweet: Pubkey,
    pub content: String, // max 500 bytes
    pub bump: u8,
}
```

## Testing

### Test Coverage

Comprehensive TypeScript tests are provided for all instructions, covering both happy and unhappy paths:

**Happy Path Tests:**

- Initialize tweet (with various edge cases: max/min length, unicode, empty, etc.)
- Like/dislike tweets (including multiple users, author reacting to own tweet)
- Remove reactions and comments
- Add comments (with edge cases)
- Tip tweets (with valid amounts)

**Unhappy Path Tests:**

- Exceeding topic/content/comment length limits
- Duplicate tweet/reaction/comment creation
- Unauthorized removal of reactions/comments
- Reacting/commenting on non-existent tweets
- Tipping with zero or too-small amounts

### Running Tests

```bash
npm install
cd anchor
anchor test
```

### Additional Notes for Evaluators

- The dApp is called "Jagongan" and is a Twitter-like social platform on Solana.
- All core features are on-chain and fully tested.
- The frontend is built with Next.js, React, and integrates Solana wallet adapter for seamless UX.
- The program is deployed to Devnet with Program ID: 47ofz98ZHkDxec7pBjBqPwq2VqhpK4h1BDhLa8h7zZWb
- Please see the test file at `anchor/tests/twitter.test.ts` for full test coverage and edge cases.
