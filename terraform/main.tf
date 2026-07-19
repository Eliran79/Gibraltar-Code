terraform {
  required_version = ">= 1.0.0"

  required_providers {
    aws = {
      source  = "hashicorp/aws"
      version = "~> 5.0"
    }
  }

  backend "s3" {
    bucket         = "gibraltar-code-terraform-state"
    key            = "gibraltar-code/terraform.tfstate"
    region         = "us-east-1"
    encrypt        = true
    dynamodb_table = "gibraltar-code-terraform-locks"
  }
}

provider "aws" {
  region = var.aws_region

  default_tags {
    tags = {
      Project     = "Gibraltar-Code"
      Environment = var.environment
      ManagedBy   = "Terraform"
    }
  }
}

# Data sources
data "aws_availability_zones" "available" {
  state = "available"
}

data "aws_caller_identity" "current" {}

# Local values
locals {
  name_prefix = "gibraltar-code-${var.environment}"
  common_tags = {
    Project     = "Gibraltar-Code"
    Environment = var.environment
  }
}
