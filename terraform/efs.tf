# EFS File System for persistent storage
resource "aws_efs_file_system" "gibraltar-code" {
  creation_token = "${local.name_prefix}-efs"
  encrypted      = true

  performance_mode = "generalPurpose"
  throughput_mode  = "bursting"

  lifecycle_policy {
    transition_to_ia = "AFTER_30_DAYS"
  }

  tags = {
    Name = "${local.name_prefix}-efs"
  }
}

# EFS Mount Targets
resource "aws_efs_mount_target" "gibraltar-code" {
  count           = 2
  file_system_id  = aws_efs_file_system.gibraltar-code.id
  subnet_id       = aws_subnet.private[count.index].id
  security_groups = [aws_security_group.efs.id]
}

# EFS Access Point
resource "aws_efs_access_point" "gibraltar-code" {
  file_system_id = aws_efs_file_system.gibraltar-code.id

  posix_user {
    gid = 1000
    uid = 1000
  }

  root_directory {
    path = "/gibraltar-code"
    creation_info {
      owner_gid   = 1000
      owner_uid   = 1000
      permissions = "755"
    }
  }

  tags = {
    Name = "${local.name_prefix}-efs-ap"
  }
}

# Security Group for EFS
resource "aws_security_group" "efs" {
  name        = "${local.name_prefix}-efs-sg"
  description = "Security group for Gibraltar-Code EFS"
  vpc_id      = aws_vpc.main.id

  ingress {
    description     = "NFS from ECS"
    from_port       = 2049
    to_port         = 2049
    protocol        = "tcp"
    security_groups = [aws_security_group.ecs.id]
  }

  egress {
    description = "Allow all outbound traffic"
    from_port   = 0
    to_port     = 0
    protocol    = "-1"
    cidr_blocks = ["0.0.0.0/0"]
  }

  tags = {
    Name = "${local.name_prefix}-efs-sg"
  }
}
